//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_impl___wrap_iter_const_string_ptr_1, __unwrap_iter_impl___wrap_iter_string_ptr_1,
    __unwrap_iter_impl_const_i8_ptr_ptr_1, __unwrap_iter_impl_const_pair_string_string_ptr_1,
    __unwrap_iter_impl_const_string_ptr_1, __unwrap_iter_impl_pair_string_string_ptr_1,
    __unwrap_iter_impl_string_ptr_1,
};
use crate::lib::__bit_reference::{__bit_iterator___bitset_2_128_0, __bit_iterator___bitset_2_128_1};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr, __wrap_iter_string_ptr,
    __wrap_iter_usize_ptr,
};
use crate::lib::__memory::pointer_traits::__to_address___wrap_iter_const_i8_ptr_0;
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_908c5, shared_ptr_Global_Value, shared_ptr_StackFrame};
use crate::lib::__utility::pair::{pair_i32_i32, pair_string_string, pair_usize_usize};
use crate::lib::regex::{__state_i8, csub_match};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{LiveRange, TopLevelLiveRange, UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, LoopInfo};
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Object};
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind, SwitchOp_Case};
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
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__hash_table::__hash_const_iterator_fc21;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_MemoryRange;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_1bb5, reverse_iterator_542c, reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr,
    reverse_iterator_Tree_ptr_ptr, reverse_iterator_WasmExport_ptr, reverse_iterator___wrap_iter_CaseInfo_ptr,
    reverse_iterator___wrap_iter_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_f23d,
    reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_BreakLocation_ptr_0e1bb, __Cr___wrap_iter_Entry_ptr_8e023,
    __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d, __Cr___wrap_iter_const_Kind_ptr_15281,
    __Cr___wrap_iter_const_Kind_ptr_d300a, __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321, __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86, __wrap_iter_0d59, __wrap_iter_14cf, __wrap_iter_2cb0,
    __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_9cd7, __wrap_iter_AddressRegion_ptr,
    __wrap_iter_AllocationObserver_ptr_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_BuiltinDensitySlot_ptr,
    __wrap_iter_CaseInfo_ptr, __wrap_iter_Cluster_ptr_ptr, __wrap_iter_CompilationDependency_ptr_ptr,
    __wrap_iter_CoverageBlock_ptr, __wrap_iter_HeapBase_ptr_ptr, __wrap_iter_HeapSnapshotTask_ptr_ptr,
    __wrap_iter_Isolate_ptr_ptr, __wrap_iter_Job_ptr_ptr, __wrap_iter_LogEventListener_ptr_ptr,
    __wrap_iter_MemoryRange_ptr, __wrap_iter_MoveListener_ptr_ptr, __wrap_iter_MutablePage_ptr_ptr,
    __wrap_iter_NumberFormatSpan_ptr, __wrap_iter_ObjectData_ptr, __wrap_iter_Sampler_ptr_ptr,
    __wrap_iter_SharedFunctionInfoAndCount_ptr, __wrap_iter_String16_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_Variable_ptr_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_WasmCompilationUnit_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_Zone_ptr_ptr, __wrap_iter_const_BasePage_ptr_ptr,
    __wrap_iter_const_ExternalPointerTag_ptr, __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __wrap_iter_const_ValueNode_ptr_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_string_view_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_dceb,
    __wrap_iter_e13a, __wrap_iter_ed40, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_fn_ptr,
    __wrap_iter_i32_ptr, __wrap_iter_pair_usize_NormalPage_ptr_ptr, __wrap_iter_pair_usize_u32_ptr,
    __wrap_iter_pair_usize_usize_ptr, __wrap_iter_u32_ptr, __wrap_iter_u8_ptr, __wrap_iter_unique_ptr_WasmCode_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232,
    __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_1897c,
    __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_26254,
    __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_6ab33, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b,
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589,
    __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_07b33,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_228da,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_48116,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5305d,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5c9f2,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_75fc4,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_84955,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_9d60c,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bcc5c,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bd2e4,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_d119d,
    __Cr___to_address_State_ptr_State_ptr_ptr_141_13f60, __Cr___to_address_State_ptr_State_ptr_ptr_141_6db37,
    __Cr___to_address_Type_Type_ptr_141_ab71a, __Cr___to_address_Value_Value_ptr_141_8056b,
    __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_a2c48,
    __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_61957,
    __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_fe8d2,
    __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_2a18a,
    __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f,
    __Cr___to_address_const_Type_Type_ptr_141_f20ba, __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c,
    __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_13fc1,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_413bc,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_77e8c,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_81c4b,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_c2fa6,
    __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_de40b,
    __Cr___to_address_const_u16_u16_ptr_141_9444a, __Cr___to_address_const_u16_u16_ptr_141_a1ae0,
    __Cr___to_address_i8_i8_ptr_141_45058, __Cr___to_address_i8_i8_ptr_141_6f51d,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9,
    __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e,
    __Cr___to_address_u16_u16_ptr_141_82f08, __Cr___to_address_u16_u16_ptr_141_9f086, __to_address_0068,
    __to_address_0074, __to_address_0238, __to_address_03e4, __to_address_045b, __to_address_0892, __to_address_0a08,
    __to_address_0a16, __to_address_16f2, __to_address_1ae0, __to_address_1ae3, __to_address_1e94, __to_address_21e2,
    __to_address_2236, __to_address_2588, __to_address_276a, __to_address_2a6a, __to_address_35bd, __to_address_43e8,
    __to_address_461a, __to_address_4678, __to_address_47ec, __to_address_4a55, __to_address_4ac8, __to_address_4be7,
    __to_address_5253, __to_address_5361, __to_address_551c, __to_address_587b, __to_address_5ab7, __to_address_5bdd,
    __to_address_5cfb, __to_address_6c2f, __to_address_70fc, __to_address_7c1a, __to_address_7c9d, __to_address_7d77,
    __to_address_7f44, __to_address_871a, __to_address_9222, __to_address_93d3, __to_address_9792, __to_address_9a5c,
    __to_address_AddressRegion, __to_address_Allocation, __to_address_AllocationObserverCounter,
    __to_address_AllocationObserver_ptr, __to_address_BasePage_ptr, __to_address_BasicBlock_ptr_ptr,
    __to_address_Block_ptr, __to_address_CachedDebuggingCode, __to_address_CachedScript_ptr, __to_address_CallTarget,
    __to_address_Capture_ptr, __to_address_Case, __to_address_CaseInfo, __to_address_Cluster_ptr,
    __to_address_CodeEntryAndPosition, __to_address_CompressedEntry_ptr, __to_address_ContinuationRecord,
    __to_address_ControlNode_ptr, __to_address_CoverageBlock, __to_address_CpuProfileDeoptFrame,
    __to_address_DFSStackEntry_ptr, __to_address_DeoptimizationExit_ptr_ptr, __to_address_DeoptimizationLiteral_ptr,
    __to_address_DeserializationUnit, __to_address_EntryInfo, __to_address_ExceptionHandler_ptr, __to_address_Flag,
    __to_address_FrameSummary, __to_address_GCRootsProvider_ptr, __to_address_GraphDecorator_ptr,
    __to_address_Handle_String_, __to_address_Handle_TrustedObject_ptr, __to_address_HandlerTableEntry_ptr,
    __to_address_HeapBase_ptr, __to_address_HeapEntry_ptr, __to_address_HeapGraphEdge_ptr,
    __to_address_HeapObjectAllocationTracker_ptr, __to_address_HeapSnapshotTask_ptr, __to_address_Instr,
    __to_address_InstructionOperand, __to_address_Instruction_ptr, __to_address_Interval,
    __to_address_IteratorsStates_ptr, __to_address_Job_ptr, __to_address_LargePage_ptr, __to_address_LiftoffVarState,
    __to_address_LiveRange_ptr, __to_address_LocalUnchecked_Message, __to_address_LocalUnchecked_Module,
    __to_address_LogEventListener_ptr, __to_address_LoopEffects_ptr_ptr, __to_address_LoopInfo,
    __to_address_LoopStackEntry_ptr, __to_address_MachineRepresentation, __to_address_MachineType,
    __to_address_MemoryRange, __to_address_ModuleTypeIndex, __to_address_MoveListener_ptr,
    __to_address_MoveOperands_ptr, __to_address_MutablePage_ptr, __to_address_Node_ptr_ptr,
    __to_address_ObjectData_ptr, __to_address_OpIndex, __to_address_OpIndex_ptr, __to_address_PatternItem,
    __to_address_PatternMap, __to_address_PinnedObjectEntry, __to_address_PooledPage, __to_address_PooledVirtualMemory,
    __to_address_PreFinalizer, __to_address_ProfileDescriptor, __to_address_ReadOnlyPage_ptr,
    __to_address_RegisterInfo_ptr_ptr, __to_address_RpoNumber_ptr, __to_address_Sample, __to_address_SampleInfo_ptr,
    __to_address_Sampler_ptr, __to_address_ScheduleGraphNode_ptr, __to_address_SerializeEmbedderFieldsCallback,
    __to_address_ShuffleWindow, __to_address_Slot, __to_address_SpillSlotInfo, __to_address_String16,
    __to_address_Tagged_Context, __to_address_Tagged_HeapObject, __to_address_Tagged_NativeContext,
    __to_address_TopLevelLiveRange_ptr, __to_address_Tree_ptr, __to_address_TurbofanCompilationJob_ptr,
    __to_address_TurbofanCompilationJob_ptr_ptr, __to_address_UnicodeString, __to_address_UnpublishedWasmCode,
    __to_address_UseCounterFeature, __to_address_UseInterval, __to_address_UsePosition_ptr, __to_address_V_Object,
    __to_address_ValueKind, __to_address_ValueNode_ptr, __to_address_ValueType, __to_address_Vector_const_u8,
    __to_address_WasmCode_ptr, __to_address_WasmCompilationUnit, __to_address_WasmExport,
    __to_address_WeakScriptHandle, __to_address_Zone_ptr, __to_address___state_i8_ptr,
    __to_address___wrap_iter_AddressRegion_ptr_0, __to_address___wrap_iter_BasePage_ptr_ptr_0,
    __to_address___wrap_iter_BreakLocation_ptr_0, __to_address___wrap_iter_CaseInfo_ptr_0,
    __to_address___wrap_iter_Cluster_ptr_ptr_0, __to_address___wrap_iter_CoverageBlock_ptr_0,
    __to_address___wrap_iter_Entry_ptr_0, __to_address___wrap_iter_HeapBase_ptr_ptr_0,
    __to_address___wrap_iter_Isolate_ptr_ptr_0, __to_address___wrap_iter_Job_ptr_ptr_0,
    __to_address___wrap_iter_MemoryRange_ptr_0, __to_address___wrap_iter_NormalPage_ptr_ptr_0,
    __to_address___wrap_iter_ObjectData_ptr_0, __to_address___wrap_iter_Sampler_ptr_ptr_0,
    __to_address___wrap_iter_String16_ptr_0, __to_address___wrap_iter_Variable_ptr_ptr_0,
    __to_address___wrap_iter_WasmCode_ptr_ptr_0, __to_address___wrap_iter_WasmExport_ptr_0,
    __to_address___wrap_iter_Zone_ptr_ptr_0, __to_address___wrap_iter_const_i32_ptr_0,
    __to_address___wrap_iter_const_string_ptr_0, __to_address___wrap_iter_const_u16_ptr_0,
    __to_address___wrap_iter_const_u32_ptr_0, __to_address___wrap_iter_const_u8_ptr_0,
    __to_address___wrap_iter_const_usize_ptr_0, __to_address___wrap_iter_f32_ptr_0, __to_address___wrap_iter_f64_ptr_0,
    __to_address___wrap_iter_fn_ptr_0, __to_address___wrap_iter_i32_ptr_0, __to_address___wrap_iter_i8_ptr_0,
    __to_address___wrap_iter_pair_usize_u32_ptr_0, __to_address___wrap_iter_string_ptr_0,
    __to_address___wrap_iter_u32_ptr_0, __to_address___wrap_iter_u8_ptr_0, __to_address___wrap_iter_usize_ptr_0,
    __to_address_a4cd, __to_address_a8d6, __to_address_b009,
    __to_address_b1ba_pair_Nestability_unique_ptr_Task_ptr_ptr, __to_address_b34f, __to_address_b60b,
    __to_address_bc04, __to_address_c26c, __to_address_c41a, __to_address_cdd5, __to_address_cf6c, __to_address_cfb2,
    __to_address_const_Allocation, __to_address_const_Block_ptr, __to_address_const_CanonicalType,
    __to_address_const_CanonicalValueType, __to_address_const_CaseInfo, __to_address_const_CodeEntryAndPosition,
    __to_address_const_CompilationDependency_ptr, __to_address_const_CoverageBlock,
    __to_address_const_CpuProfileDeoptFrame, __to_address_const_Interval, __to_address_const_LocalUnchecked_Message,
    __to_address_const_LocalUnchecked_Module, __to_address_const_MachineRepresentation, __to_address_const_MachineType,
    __to_address_const_MapRef, __to_address_const_ModuleTypeIndex, __to_address_const_MutablePage_ptr,
    __to_address_const_Node_ptr, __to_address_const_OpIndex, __to_address_const_PatternItem,
    __to_address_const_PatternMap, __to_address_const_PinnedObjectEntry, __to_address_const_ReadOnlyPage_ptr,
    __to_address_const_Sample, __to_address_const_SpeculationMode, __to_address_const_String16,
    __to_address_const_Tagged_Context, __to_address_const_UnicodeString, __to_address_const_UseCounterFeature,
    __to_address_const_ValueKind, __to_address_const_ValueType, __to_address_const_Variable_ptr,
    __to_address_const_WasmExport, __to_address_const_bool, __to_address_const_csub_match, __to_address_const_f32,
    __to_address_const_f64, __to_address_const_fn, __to_address_const_i32, __to_address_const_pair_fn_void_ptr,
    __to_address_const_pair_i32_i32, __to_address_const_pair_string_string, __to_address_const_pair_usize_const_i8_ptr,
    __to_address_const_shared_ptr_Global_Value, __to_address_const_shared_ptr_StackFrame, __to_address_const_string,
    __to_address_const_u32, __to_address_const_u8, __to_address_const_usize, __to_address_const_vector_ValueType,
    __to_address_const_vector_u8, __to_address_csub_match, __to_address_d090, __to_address_d3a0, __to_address_d8f7,
    __to_address_e34e, __to_address_e542, __to_address_e772, __to_address_ea75, __to_address_edd8, __to_address_f272,
    __to_address_f32, __to_address_f530, __to_address_f64, __to_address_fc66, __to_address_fca1, __to_address_fn,
    __to_address_i16, __to_address_i32, __to_address_i32_ptr, __to_address_isize,
    __to_address_pair_InstanceType_MapRef, __to_address_pair_Nestability_unique_ptr_Task,
    __to_address_pair_Tagged_String__i32_ptr, __to_address_pair_fn_void_ptr_ptr, __to_address_pair_i32_Node_ptr,
    __to_address_pair_i32_V8StackTraceId_ptr, __to_address_pair_i32_i32, __to_address_pair_i32_usize,
    __to_address_pair_span_const_u8_span_const_u8, __to_address_pair_string_string, __to_address_pair_u32_u32,
    __to_address_pair_usize_const_i8_ptr, __to_address_pair_usize_usize_ptr, __to_address_shared_ptr_Global_Value,
    __to_address_shared_ptr_StackFrame, __to_address_string, __to_address_string_view,
    __to_address_tuple_ValueNode_ptr_i32, __to_address_u32, __to_address_u8, __to_address_unique_ptr_CpuProfile,
    __to_address_unique_ptr_DelayedEventBase_ptr, __to_address_unique_ptr_HeapSnapshot,
    __to_address_unique_ptr_IdleTask_ptr, __to_address_unique_ptr_Inspectable, __to_address_unique_ptr_Task,
    __to_address_unique_ptr_Task_ptr, __to_address_unique_ptr_V8ConsoleMessage_ptr, __to_address_usize_ptr,
    __to_address_vector_DeserializationUnit_ptr, __to_address_vector_ValueType, __to_address_vector_u8,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile,
    unique_ptr_DelayedEventBase, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage, unique_ptr_WasmCode,
    unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_i32_50d3;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    pair_Handle_String__Handle_Object, pair_InstanceType_MapRef, pair_Nestability_unique_ptr_Task, pair_String16_5977,
    pair_Tagged_String__i32, pair_const_PendingAssessment_ptr_i32, pair_const_void_ptr_const_void_ptr,
    pair_i32_Node_ptr, pair_i32_V8StackTraceId, pair_i32_usize, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8, pair_u32_u32, pair_usize_NormalPage_ptr, pair_usize_const_i8_ptr, pair_usize_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_DeserializationUnit, vector_ValueType, vector_u8};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_933d, __deque_iterator_fe89};
use crate::src::copies::lib::map::{__map_const_iterator_2c4c, __map_const_iterator_ce21};
use crate::src::copies::lib::tuple::{tuple_ValueNode_ptr_i32, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_SourceTextModule, Handle_InState_SourceTextModule_5_6,
    Handle_String_, Handle_TrustedObject,
};
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweepingOnMutatorThreadObserver;
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{ControlNode, ValueNode};
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternItem, PatternMap};
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize,
    UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize,
};
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_NativeContext};
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo};
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, CpuProfile_SampleInfo};
use crate::src::regexp::regexp_ast::{Capture, Interval, Tree};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::{CanonicalValueType, ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{CallTarget, WasmExport};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;
use crate::third_party::inspector_protocol::crdtp::json::State;

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4493 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e0f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_20f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_236a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6acc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3b08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_adc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ffd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_back_insert_iterator_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0a72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_66d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_466d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e2ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fe8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_298c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b679 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2b42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7834 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ce7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5de0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e8ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b364 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_reverse_iterator_CaseInfo_ptr_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_reverse_iterator_Case_ptr_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_reverse_iterator_Tree_ptr_ptr_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d5f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AtomicSlot_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_f64_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_f32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_i32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_isize_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_i16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_i8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_u8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_u32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_usize_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnalignedSlot_u16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_iterator_0 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_4493 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: __bit_iterator___bitset_2_128_0,
        __iter: __bit_iterator___bitset_2_128_0,
    ) -> __bit_iterator___bitset_2_128_0 {
        __iter
    }
}

impl __unwrap_iter_impl_e0f8 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: __bit_iterator___bitset_2_128_1,
        __iter: __bit_iterator___bitset_2_128_1,
    ) -> __bit_iterator___bitset_2_128_1 {
        __iter
    }
}

impl __unwrap_iter_impl_20f3 {
    #[inline]
    pub unsafe fn __rewrap(p1: __deque_iterator_fe89, __iter: __deque_iterator_fe89) -> __deque_iterator_fe89 { __iter }
}

impl __unwrap_iter_impl_236a {
    #[inline]
    pub unsafe fn __rewrap(p1: __deque_iterator_31f5, __iter: __deque_iterator_31f5) -> __deque_iterator_31f5 { __iter }
}

impl __unwrap_iter_impl_back_insert_iterator_string_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_string,
        __iter: back_insert_iterator_string,
    ) -> back_insert_iterator_string {
        __iter
    }
}

impl __unwrap_iter_impl_0a72 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_vector_MemoryRange,
        __iter: back_insert_iterator_vector_MemoryRange,
    ) -> back_insert_iterator_vector_MemoryRange {
        __iter
    }
}

impl __unwrap_iter_impl_66d0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: move_iterator___wrap_iter_unique_ptr_Task_ptr,
        __iter: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    ) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_466d {
    #[inline]
    pub unsafe fn __rewrap(p1: move_iterator_1808, __iter: move_iterator_1808) -> move_iterator_1808 { __iter }
}

impl __unwrap_iter_impl_e2ec {
    #[inline]
    pub unsafe fn __rewrap(
        p1: move_iterator___wrap_iter_PooledPage_ptr,
        __iter: move_iterator___wrap_iter_PooledPage_ptr,
    ) -> move_iterator___wrap_iter_PooledPage_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_fe8d {
    #[inline]
    pub unsafe fn __rewrap(p1: move_iterator_9eee, __iter: move_iterator_9eee) -> move_iterator_9eee { __iter }
}

impl __unwrap_iter_impl_298c {
    #[inline]
    pub unsafe fn __rewrap(p1: move_iterator_02cd, __iter: move_iterator_02cd) -> move_iterator_02cd { __iter }
}

impl __unwrap_iter_impl_b679 {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_542c, __iter: reverse_iterator_542c) -> reverse_iterator_542c { __iter }
}

impl __unwrap_iter_impl_2b42 {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_f23d, __iter: reverse_iterator_f23d) -> reverse_iterator_f23d { __iter }
}

impl __unwrap_iter_impl_7834 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_CaseInfo_ptr,
        __iter: reverse_iterator___wrap_iter_CaseInfo_ptr,
    ) -> reverse_iterator___wrap_iter_CaseInfo_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_ce7c {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_WasmExport_ptr,
        __iter: reverse_iterator___wrap_iter_WasmExport_ptr,
    ) -> reverse_iterator___wrap_iter_WasmExport_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_5de0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_pair_i32_Node_ptr_ptr,
        __iter: reverse_iterator_pair_i32_Node_ptr_ptr,
    ) -> reverse_iterator_pair_i32_Node_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_e8ed {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_1bb5, __iter: reverse_iterator_1bb5) -> reverse_iterator_1bb5 { __iter }
}

impl __unwrap_iter_impl_b364 {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_ca97, __iter: reverse_iterator_ca97) -> reverse_iterator_ca97 { __iter }
}

impl __unwrap_iter_impl_reverse_iterator_CaseInfo_ptr_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_CaseInfo_ptr,
        __iter: reverse_iterator_CaseInfo_ptr,
    ) -> reverse_iterator_CaseInfo_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_reverse_iterator_Case_ptr_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_Case_ptr,
        __iter: reverse_iterator_Case_ptr,
    ) -> reverse_iterator_Case_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_reverse_iterator_Tree_ptr_ptr_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_Tree_ptr_ptr,
        __iter: reverse_iterator_Tree_ptr_ptr,
    ) -> reverse_iterator_Tree_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_d5f5 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_WasmExport_ptr,
        __iter: reverse_iterator_WasmExport_ptr,
    ) -> reverse_iterator_WasmExport_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_const_iterator_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: ZoneCompactSet_MapRef_const_iterator,
        __iter: ZoneCompactSet_MapRef_const_iterator,
    ) -> ZoneCompactSet_MapRef_const_iterator {
        __iter
    }
}

impl __unwrap_iter_impl_4493 {
    #[inline]
    pub unsafe fn __unwrap(__i: __bit_iterator___bitset_2_128_0) -> __bit_iterator___bitset_2_128_0 { __i }
}

impl __unwrap_iter_impl_e0f8 {
    #[inline]
    pub unsafe fn __unwrap(__i: __bit_iterator___bitset_2_128_1) -> __bit_iterator___bitset_2_128_1 { __i }
}

impl __unwrap_iter_impl_20f3 {
    #[inline]
    pub unsafe fn __unwrap(__i: __deque_iterator_fe89) -> __deque_iterator_fe89 { __i }
}

impl __unwrap_iter_impl_236a {
    #[inline]
    pub unsafe fn __unwrap(__i: __deque_iterator_31f5) -> __deque_iterator_31f5 { __i }
}

impl __unwrap_iter_impl_6acc {
    #[inline]
    pub unsafe fn __unwrap(__i: __deque_iterator_933d) -> __deque_iterator_933d { __i }
}

impl __unwrap_iter_impl_3b08 {
    #[inline]
    pub unsafe fn __unwrap(__i: __hash_const_iterator_fc21) -> __hash_const_iterator_fc21 { __i }
}

impl __unwrap_iter_impl_a188 {
    #[inline]
    pub unsafe fn __unwrap(__i: __map_const_iterator_ce21) -> __map_const_iterator_ce21 { __i }
}

impl __unwrap_iter_impl_adc9 {
    #[inline]
    pub unsafe fn __unwrap(__i: __map_const_iterator_2c4c) -> __map_const_iterator_2c4c { __i }
}

impl __unwrap_iter_impl_ffd1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __tree_const_iterator_i32_50d3) -> __tree_const_iterator_i32_50d3 { __i }
}

impl __unwrap_iter_impl_back_insert_iterator_string_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_string) -> back_insert_iterator_string { __i }
}

impl __unwrap_iter_impl_0a72 {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_vector_MemoryRange) -> back_insert_iterator_vector_MemoryRange {
        __i
    }
}

impl __unwrap_iter_impl_66d0 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    ) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
        __i
    }
}

impl __unwrap_iter_impl_466d {
    #[inline]
    pub unsafe fn __unwrap(__i: move_iterator_1808) -> move_iterator_1808 { __i }
}

impl __unwrap_iter_impl_e2ec {
    #[inline]
    pub unsafe fn __unwrap(__i: move_iterator___wrap_iter_PooledPage_ptr) -> move_iterator___wrap_iter_PooledPage_ptr {
        __i
    }
}

impl __unwrap_iter_impl_fe8d {
    #[inline]
    pub unsafe fn __unwrap(__i: move_iterator_9eee) -> move_iterator_9eee { __i }
}

impl __unwrap_iter_impl_298c {
    #[inline]
    pub unsafe fn __unwrap(__i: move_iterator_02cd) -> move_iterator_02cd { __i }
}

impl __unwrap_iter_impl_b679 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_542c) -> reverse_iterator_542c { __i }
}

impl __unwrap_iter_impl_2b42 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_f23d) -> reverse_iterator_f23d { __i }
}

impl __unwrap_iter_impl_7834 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator___wrap_iter_CaseInfo_ptr,
    ) -> reverse_iterator___wrap_iter_CaseInfo_ptr {
        __i
    }
}

impl __unwrap_iter_impl_ce7c {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator___wrap_iter_WasmExport_ptr,
    ) -> reverse_iterator___wrap_iter_WasmExport_ptr {
        __i
    }
}

impl __unwrap_iter_impl_5de0 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_pair_i32_Node_ptr_ptr) -> reverse_iterator_pair_i32_Node_ptr_ptr {
        __i
    }
}

impl __unwrap_iter_impl_e8ed {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_1bb5) -> reverse_iterator_1bb5 { __i }
}

impl __unwrap_iter_impl_b364 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_ca97) -> reverse_iterator_ca97 { __i }
}

impl __unwrap_iter_impl_reverse_iterator_CaseInfo_ptr_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_CaseInfo_ptr) -> reverse_iterator_CaseInfo_ptr { __i }
}

impl __unwrap_iter_impl_reverse_iterator_Case_ptr_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_Case_ptr) -> reverse_iterator_Case_ptr { __i }
}

impl __unwrap_iter_impl_reverse_iterator_Tree_ptr_ptr_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_Tree_ptr_ptr) -> reverse_iterator_Tree_ptr_ptr { __i }
}

impl __unwrap_iter_impl_d5f5 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_WasmExport_ptr) -> reverse_iterator_WasmExport_ptr { __i }
}

impl __unwrap_iter_impl_AtomicSlot_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: AtomicSlot) -> AtomicSlot { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_f64_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_f64) -> UnalignedSlot_f64 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_f32_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_f32) -> UnalignedSlot_f32 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_i32_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_i32) -> UnalignedSlot_i32 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_isize_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_isize) -> UnalignedSlot_isize { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_i16_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_i16) -> UnalignedSlot_i16 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_i8_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_i8) -> UnalignedSlot_i8 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_u8_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_u8) -> UnalignedSlot_u8 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_u32_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_u32) -> UnalignedSlot_u32 { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_usize_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_usize) -> UnalignedSlot_usize { __i }
}

impl __unwrap_iter_impl_UnalignedSlot_u16_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: UnalignedSlot_u16) -> UnalignedSlot_u16 { __i }
}

impl __unwrap_iter_impl_const_iterator_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: ZoneCompactSet_MapRef_const_iterator) -> ZoneCompactSet_MapRef_const_iterator { __i }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_State_ptr_ptr_1_30cbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_u16_ptr_1_5760b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_bool_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i8_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_u16_ptr_1_79368 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_f32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_UnicodeString_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_csub_match_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_i32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9dcf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_65c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5400 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b17b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_279c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cafa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e949 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ae46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a213 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_fn_void_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e4d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bd3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_effb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9f6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_vector_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_vector_ValueType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_u16_ptr_1_a48b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Allocation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Sample_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CpuProfileDeoptFrame_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_UseCounterFeature_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f3b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_PatternItem_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_PatternMap_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CodeEntryAndPosition_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CoverageBlock_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e3d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6ea7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_10d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b059 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ecdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_MachineType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_PinnedObjectEntry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_85cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SpeculationMode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Tagged_Context_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CaseInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CompilationDependency_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_MapRef_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_Block_ptr_ptr_1_1654f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_OpIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_23c55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Interval_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CanonicalValueType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ModuleTypeIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CanonicalType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ValueKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ValueType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WasmExport_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_String16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BasePage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3ef4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_HeapBase_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MoveListener_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PreFinalizer_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AllocationObserver_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6c9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnicodeString_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i32_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_isize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___state_i8_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Entry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_730f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_66a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5a24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_u16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_544d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4237 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b94e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ad8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_387a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_6cf22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_BasePage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_13aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_HeapBase_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d2c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9597 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_f32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d6b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b910 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fd06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_pair_usize_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9a4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a91f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8e3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_75ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f5d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fccb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_80be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_db0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_MemoryRange_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_AddressRegion_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8214 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_BreakLocation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fdff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Cluster_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_CoverageBlock_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6947 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Isolate_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Job_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_db96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_da4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_NormalPage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_14f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_ObjectData_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5ea0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Variable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Zone_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_CaseInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_90de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_WasmCode_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5ada {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_WasmExport_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Sampler_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_String16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e8d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_fn_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_csub_match_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0776 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_i32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_i32_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_15d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d102 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0fd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_88561 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_421bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ea184 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_eb7b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_36c76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ecfeb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_u32_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_0d603 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5f35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0942 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1b02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5f66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_d87dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_fn_void_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_7e3e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_shared_ptr_Global_Value_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_string_view_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_36e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a30f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_ValueNode_ptr_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_31d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_IdleTask_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_Task_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_Task_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_CpuProfile_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_HeapSnapshot_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ce33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_40df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_12fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9e01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_unique_ptr_Inspectable_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4eb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_455a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_ValueType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_usize_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_u16_ptr_1_b7db4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Allocation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_Node_ptr_ptr_1_16c4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Sample_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CpuProfileDeoptFrame_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UseCounterFeature_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MemoryRange_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AddressRegion_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9d50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Vector_const_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PatternItem_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PatternMap_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AllocationObserverCounter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Cluster_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CodeEntryAndPosition_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ContinuationRecord_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CoverageBlock_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SampleInfo_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DeoptimizationLiteral_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e4c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5469 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FrameSummary_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_GCRootsProvider_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0945 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Handle_String__ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Handle_TrustedObject_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_HeapEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_HeapGraphEdge_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_670a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_EntryInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LargePage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Job_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LocalUnchecked_Message_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LocalUnchecked_Module_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LogEventListener_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MachineRepresentation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MachineType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PooledVirtualMemory_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MutablePage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_MutablePage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_NormalPage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PinnedObjectEntry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PooledPage_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ReadOnlyPage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ReadOnlyPage_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CompressedEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8f31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tagged_Context_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tagged_HeapObject_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tagged_NativeContext_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_11c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TurbofanCompilationJob_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Zone_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BasicBlock_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LoopStackEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ExceptionHandler_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_IteratorsStates_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CaseInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DFSStackEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DeoptimizationExit_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_5919d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_GraphDecorator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_a7496 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Instruction_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_InstructionOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ScheduleGraphNode_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LiveRange_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LoopInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MoveOperands_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Node_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_Node_ptr_ptr_1_05ee7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ObjectData_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_14cbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_RpoNumber_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TopLevelLiveRange_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UseInterval_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UsePosition_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_Block_ptr_ptr_1_b3439 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Instr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OpIndex_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OpIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_efda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9e74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b50c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_00ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b4b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_66ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7526 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6961 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_235f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1a3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b5c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Case_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_V_Object_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ShuffleWindow_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_RegisterInfo_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BasicBlock_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_8f1c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ControlNode_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LoopEffects_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_HandlerTableEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_Node_ptr_ptr_1_9db0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SpillSlotInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Variable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Variable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ValueNode_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Capture_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Interval_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tree_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WeakScriptHandle_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CallTarget_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CachedDebuggingCode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Value_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DeserializationUnit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Slot_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LiftoffVarState_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ModuleTypeIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_UnpublishedWasmCode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ValueKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ValueType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmCode_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmCompilationUnit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmExport_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Sampler_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_State_ptr_ptr_1_d35b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_String16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CachedScript_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_HeapSnapshotTask_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ProfileDescriptor_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fn_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_fn_ptr_1 {
    pub _empty: u8,
}

impl __Cr___unwrap_iter_impl_State_ptr_ptr_1_30cbd {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Formatter_State,
        __unwrapped_iter: *mut *mut Formatter_State,
    ) -> *mut *mut Formatter_State {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_State_ptr_State_ptr_ptr_141_13f60(__orig_iter)))
    }
}

impl crate::lib::__algorithm::unwrap_iter::__unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_i8_ptr_d14fd(__orig_iter: *mut i8, __unwrapped_iter: *mut i8) -> *mut i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_i8_i8_ptr_141_45058(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_u16_ptr_1_5760b {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut u16, __unwrapped_iter: *mut u16) -> *mut u16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_u16_u16_ptr_141_9f086(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *const i8, __unwrapped_iter: *mut *const i8) -> *mut *const i8 {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_ptr_i8_ptr_ptr_082ea(
        __orig_iter: *const *const i8,
        __unwrapped_iter: *const *const i8,
    ) -> *const *const i8 {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_const_u16_ptr_1_79368 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const u16, __unwrapped_iter: *const u16) -> *const u16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_u16_u16_ptr_141_9444a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_f64_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const f64, __unwrapped_iter: *const f64) -> *const f64 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_f64(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_f32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const f32, __unwrapped_iter: *const f32) -> *const f32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_f32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const i32, __unwrapped_iter: *const i32) -> *const i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_csub_match_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const csub_match, __unwrapped_iter: *const csub_match) -> *const csub_match {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_csub_match(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_pair_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_i32_i32,
        __unwrapped_iter: *const pair_i32_i32,
    ) -> *const pair_i32_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_i32_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ae46 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_usize_const_i8_ptr,
        __unwrapped_iter: *const pair_usize_const_i8_ptr,
    ) -> *const pair_usize_const_i8_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_usize_const_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_string_ptr_c92ea(
        __orig_iter: *const string,
        __unwrapped_iter: *const string,
    ) -> *const string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const vector_u8, __unwrapped_iter: *const vector_u8) -> *const vector_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_vector_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const u8, __unwrapped_iter: *const u8) -> *const u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const u32, __unwrapped_iter: *const u32) -> *const u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_u32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const usize, __unwrapped_iter: *const usize) -> *const usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_usize(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_const_u16_ptr_1_a48b5 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const u16, __unwrapped_iter: *const u16) -> *const u16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_u16_u16_ptr_141_a1ae0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Allocation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const AllocationProfile_Allocation,
        __unwrapped_iter: *const AllocationProfile_Allocation,
    ) -> *const AllocationProfile_Allocation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Allocation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Sample_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const AllocationProfile_Sample,
        __unwrapped_iter: *const AllocationProfile_Sample,
    ) -> *const AllocationProfile_Sample {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Sample(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CpuProfileDeoptFrame_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CpuProfileDeoptFrame,
        __unwrapped_iter: *const CpuProfileDeoptFrame,
    ) -> *const CpuProfileDeoptFrame {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CpuProfileDeoptFrame(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_UseCounterFeature_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Isolate_UseCounterFeature,
        __unwrapped_iter: *const Isolate_UseCounterFeature,
    ) -> *const Isolate_UseCounterFeature {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_UseCounterFeature(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f3b5 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DiscriminatedUnion_f0d8,
        __unwrapped_iter: *const DiscriminatedUnion_f0d8,
    ) -> *const DiscriminatedUnion_f0d8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_16f2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CodeEntryAndPosition_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CodeEntryAndPosition,
        __unwrapped_iter: *const CodeEntryAndPosition,
    ) -> *const CodeEntryAndPosition {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CodeEntryAndPosition(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CoverageBlock_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CoverageBlock,
        __unwrapped_iter: *const CoverageBlock,
    ) -> *const CoverageBlock {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CoverageBlock(__orig_iter)))
    }
}

impl __unwrap_iter_impl_e3d9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DirectHandleUnchecked_JSMessageObject,
        __unwrapped_iter: *const DirectHandleUnchecked_JSMessageObject,
    ) -> *const DirectHandleUnchecked_JSMessageObject {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7f44(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6ea7 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DirectHandleUnchecked_SourceTextModule,
        __unwrapped_iter: *const DirectHandleUnchecked_SourceTextModule,
    ) -> *const DirectHandleUnchecked_SourceTextModule {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_47ec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_10d2 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const LocalUnchecked_Message,
        __unwrapped_iter: *const LocalUnchecked_Message,
    ) -> *const LocalUnchecked_Message {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_LocalUnchecked_Message(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b059 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const LocalUnchecked_Module,
        __unwrapped_iter: *const LocalUnchecked_Module,
    ) -> *const LocalUnchecked_Module {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_LocalUnchecked_Module(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ecdf {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const MachineRepresentation,
        __unwrapped_iter: *const MachineRepresentation,
    ) -> *const MachineRepresentation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MachineRepresentation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_MachineType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const MachineType,
        __unwrapped_iter: *const MachineType,
    ) -> *const MachineType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MachineType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_PinnedObjectEntry_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const PinnedObjectEntry,
        __unwrapped_iter: *const PinnedObjectEntry,
    ) -> *const PinnedObjectEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_PinnedObjectEntry(__orig_iter)))
    }
}

impl __unwrap_iter_impl_85cf {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SerializeEmbedderFieldsCallback,
        __unwrapped_iter: *const SerializeEmbedderFieldsCallback,
    ) -> *const SerializeEmbedderFieldsCallback {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_93d3(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SpeculationMode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SpeculationMode,
        __unwrapped_iter: *const SpeculationMode,
    ) -> *const SpeculationMode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SpeculationMode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Tagged_Context_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Tagged_Context,
        __unwrapped_iter: *const Tagged_Context,
    ) -> *const Tagged_Context {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Tagged_Context(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const CaseInfo, __unwrapped_iter: *const CaseInfo) -> *const CaseInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CaseInfo(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CompilationDependency_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const CompilationDependency,
        __unwrapped_iter: *mut *const CompilationDependency,
    ) -> *mut *const CompilationDependency {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CompilationDependency_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_MapRef_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const MapRef, __unwrapped_iter: *const MapRef) -> *const MapRef {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MapRef(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Type, __unwrapped_iter: *const Type) -> *const Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_Type_Type_ptr_141_f20ba(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_Block_ptr_ptr_1_1654f {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *const Block, __unwrapped_iter: *mut *const Block) -> *mut *const Block {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Block_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_OpIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const OpIndex, __unwrapped_iter: *const OpIndex) -> *const OpIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_OpIndex(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_23c55 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *const BasicBlock,
        __unwrapped_iter: *const *const BasicBlock,
    ) -> *const *const BasicBlock {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_Interval_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Interval, __unwrapped_iter: *const Interval) -> *const Interval {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Interval(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ModuleTypeIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ModuleTypeIndex,
        __unwrapped_iter: *const ModuleTypeIndex,
    ) -> *const ModuleTypeIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ModuleTypeIndex(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ValueKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ValueKind, __unwrapped_iter: *const ValueKind) -> *const ValueKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ValueKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ValueType, __unwrapped_iter: *const ValueType) -> *const ValueType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ValueType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const WasmExport, __unwrapped_iter: *const WasmExport) -> *const WasmExport {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WasmExport(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BasePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut BasePage,
        __unwrapped_iter: *mut *mut BasePage,
    ) -> *mut *mut BasePage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BasePage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3ef4 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BasicPersistent_MicrotaskQueue_1c92,
        __unwrapped_iter: *mut BasicPersistent_MicrotaskQueue_1c92,
    ) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9a5c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_HeapBase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut HeapBase,
        __unwrapped_iter: *mut *mut HeapBase,
    ) -> *mut *mut HeapBase {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HeapBase_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MoveListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut MoveListener,
        __unwrapped_iter: *mut *mut MoveListener,
    ) -> *mut *mut MoveListener {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MoveListener_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PreFinalizer_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PreFinalizer, __unwrapped_iter: *mut PreFinalizer) -> *mut PreFinalizer {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PreFinalizer(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AllocationObserver_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut StatsCollector_AllocationObserver,
        __unwrapped_iter: *mut *mut StatsCollector_AllocationObserver,
    ) -> *mut *mut StatsCollector_AllocationObserver {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AllocationObserver_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6c9a {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
        __unwrapped_iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_0892(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f64_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut f64, __unwrapped_iter: *mut f64) -> *mut f64 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f64(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut f32, __unwrapped_iter: *mut f32) -> *mut f32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_UnicodeString_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut UnicodeString,
        __unwrapped_iter: *mut UnicodeString,
    ) -> *mut UnicodeString {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_UnicodeString(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i32_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut i32, __unwrapped_iter: *mut *mut i32) -> *mut *mut i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_i32_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut i32, __unwrapped_iter: *mut i32) -> *mut i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl___state_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut __state_i8,
        __unwrapped_iter: *mut *mut __state_i8,
    ) -> *mut *mut __state_i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address___state_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_i8_ptr,
        __unwrapped_iter: *const i8,
    ) -> __wrap_iter_const_i8_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_i8_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_730f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
        __unwrapped_iter: *const *const HeapObjectHeader,
    ) -> __wrap_iter_const_HeapObjectHeader_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_7c1a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_66a5 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_6549,
        __unwrapped_iter: *const pair_span_const_u8_span_const_u8,
    ) -> __wrap_iter_6549 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_4be7(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_string_ptr,
        __unwrapped_iter: *const string,
    ) -> __wrap_iter_const_string_ptr {
        __orig_iter.__Cr_op_add_isize_const_d7750(rt::ptr_diff(
            __unwrapped_iter,
            __to_address___wrap_iter_const_string_ptr_0(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_u8_ptr,
        __unwrapped_iter: *const u8,
    ) -> __wrap_iter_const_u8_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_u8_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_usize_ptr,
        __unwrapped_iter: *const usize,
    ) -> __wrap_iter_const_usize_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_usize_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_544d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_769d,
        __unwrapped_iter: *const DiscriminatedUnion_f0d8,
    ) -> __wrap_iter_769d {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_bc04(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b94e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_ExternalPointerTag_ptr,
        __unwrapped_iter: *const ExternalPointerTag,
    ) -> __wrap_iter_const_ExternalPointerTag_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_7c9d(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_387a3 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_const_Kind_ptr_15281,
        __unwrapped_iter: *const Simd128BinopOp_Kind,
    ) -> __Cr___wrap_iter_const_Kind_ptr_15281 {
        __orig_iter.op_add(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_fe8d2(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_6cf22 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_const_Kind_ptr_d300a,
        __unwrapped_iter: *const Simd128UnaryOp_Kind,
    ) -> __Cr___wrap_iter_const_Kind_ptr_d300a {
        __orig_iter.op_add(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_61957(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl___wrap_iter_BasePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_BasePage_ptr_ptr,
        __unwrapped_iter: *mut *mut BasePage,
    ) -> __wrap_iter_BasePage_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_BasePage_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_13aa {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_BasePage_ptr_ptr,
        __unwrapped_iter: *const *mut BasePage,
    ) -> __wrap_iter_const_BasePage_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_4678(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_HeapBase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_HeapBase_ptr_ptr,
        __unwrapped_iter: *mut *mut HeapBase,
    ) -> __wrap_iter_HeapBase_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_HeapBase_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d2c1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_MoveListener_ptr_ptr,
        __unwrapped_iter: *mut *mut MoveListener,
    ) -> __wrap_iter_MoveListener_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_70fc(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3981 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_AllocationObserver_ptr_ptr,
        __unwrapped_iter: *mut *mut StatsCollector_AllocationObserver,
    ) -> __wrap_iter_AllocationObserver_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_1ae3(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9597 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_9cd7,
        __unwrapped_iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) -> __wrap_iter_9cd7 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_0074(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter_i32_ptr, __unwrapped_iter: *mut i32) -> __wrap_iter_i32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_i32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b910 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_0d59,
        __unwrapped_iter: *mut pair_span_const_u8_span_const_u8,
    ) -> __wrap_iter_0d59 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_e34e(__orig_iter)))
    }
}

impl __unwrap_iter_impl_fd06 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_ed40,
        __unwrapped_iter: *mut pair_span_const_u8_f2cd,
    ) -> __wrap_iter_ed40 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_d090(__orig_iter)))
    }
}

impl __unwrap_iter_impl_8e3c {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_2cb0,
        __unwrapped_iter: *mut pair_String16_5977,
    ) -> __wrap_iter_2cb0 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_fca1(__orig_iter)))
    }
}

impl __unwrap_iter_impl_75ce {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
        __unwrapped_iter: *mut __Cr_pair_fn_void_ptr_b2c61,
    ) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_6c2f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f5d6 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
        __unwrapped_iter: *mut __Cr_pair_fn_void_ptr_77475,
    ) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_cdd5(__orig_iter)))
    }
}

impl __unwrap_iter_impl_fccb {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
        __unwrapped_iter: *mut __Cr_shared_ptr_BackingStore_908c5,
    ) -> __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_43e8(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_string_ptr,
        __unwrapped_iter: *mut string,
    ) -> __wrap_iter_string_ptr {
        __orig_iter.__Cr_op_add_isize_const_20106(rt::ptr_diff(
            __unwrapped_iter,
            __to_address___wrap_iter_string_ptr_0(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_db0d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_545b,
        __unwrapped_iter: *mut variant_HistogramUpdate_4b84,
    ) -> __wrap_iter_545b {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_5253(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter_u8_ptr, __unwrapped_iter: *mut u8) -> __wrap_iter_u8_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_u8_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter_usize_ptr, __unwrapped_iter: *mut usize) -> __wrap_iter_usize_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_usize_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_MemoryRange_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_MemoryRange_ptr,
        __unwrapped_iter: *mut MemoryRange,
    ) -> __wrap_iter_MemoryRange_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_MemoryRange_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_AddressRegion_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_AddressRegion_ptr,
        __unwrapped_iter: *mut AddressRegion,
    ) -> __wrap_iter_AddressRegion_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_AddressRegion_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6947 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_dceb,
        __unwrapped_iter: *mut *mut HeapObjectAllocationTracker,
    ) -> __wrap_iter_dceb {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_5bdd(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Isolate_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Isolate_ptr_ptr,
        __unwrapped_iter: *mut *mut Isolate,
    ) -> __wrap_iter_Isolate_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Isolate_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Job_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Job_ptr_ptr,
        __unwrapped_iter: *mut *mut LazyCompileDispatcher_Job,
    ) -> __wrap_iter_Job_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Job_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_db96 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_LogEventListener_ptr_ptr,
        __unwrapped_iter: *mut *mut LogEventListener,
    ) -> __wrap_iter_LogEventListener_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_c26c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_da4e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_MutablePage_ptr_ptr,
        __unwrapped_iter: *mut *mut MutablePage,
    ) -> __wrap_iter_MutablePage_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_f530(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_NormalPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
        __unwrapped_iter: *mut *mut NormalPage,
    ) -> __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_NormalPage_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5ea0 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Tagged_HeapObject_ptr,
        __unwrapped_iter: *mut Tagged_HeapObject,
    ) -> __wrap_iter_Tagged_HeapObject_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_cfb2(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Zone_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Zone_ptr_ptr,
        __unwrapped_iter: *mut *mut Zone,
    ) -> __wrap_iter_Zone_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Zone_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_CaseInfo_ptr,
        __unwrapped_iter: *mut CaseInfo,
    ) -> __wrap_iter_CaseInfo_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_CaseInfo_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5ada {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_WasmCompilationUnit_ptr,
        __unwrapped_iter: *mut WasmCompilationUnit,
    ) -> __wrap_iter_WasmCompilationUnit_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_ea75(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_WasmExport_ptr,
        __unwrapped_iter: *mut WasmExport,
    ) -> __wrap_iter_WasmExport_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_WasmExport_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Sampler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Sampler_ptr_ptr,
        __unwrapped_iter: *mut *mut Sampler,
    ) -> __wrap_iter_Sampler_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Sampler_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_String16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_String16_ptr,
        __unwrapped_iter: *mut String16,
    ) -> __wrap_iter_String16_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_String16_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_e8d6 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_HeapSnapshotTask_ptr_ptr,
        __unwrapped_iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> __wrap_iter_HeapSnapshotTask_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_9792(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_fn_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_fn_ptr,
        __unwrapped_iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> __wrap_iter_fn_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_fn_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_csub_match_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut csub_match, __unwrapped_iter: *mut csub_match) -> *mut csub_match {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_csub_match(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0776 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
        __unwrapped_iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
    ) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_d3a0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut pair_i32_i32, __unwrapped_iter: *mut pair_i32_i32) -> *mut pair_i32_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_i32_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_i32_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_i32_usize,
        __unwrapped_iter: *mut pair_i32_usize,
    ) -> *mut pair_i32_usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_i32_usize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_i32_Node_ptr,
        __unwrapped_iter: *mut pair_i32_Node_ptr,
    ) -> *mut pair_i32_Node_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_i32_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_15d1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut pair_i32_V8StackTraceId,
        __unwrapped_iter: *mut *mut pair_i32_V8StackTraceId,
    ) -> *mut *mut pair_i32_V8StackTraceId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_i32_V8StackTraceId_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d102 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_span_const_u8_span_const_u8,
        __unwrapped_iter: *mut pair_span_const_u8_span_const_u8,
    ) -> *mut pair_span_const_u8_span_const_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_span_const_u8_span_const_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0fd8 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_span_const_u8_f2cd,
        __unwrapped_iter: *mut pair_span_const_u8_f2cd,
    ) -> *mut pair_span_const_u8_f2cd {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7d77(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_88561 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_5423f,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_5423f,
    ) -> *mut __Cr_pair_span_const_u8_member_5423f {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_421bc {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_1a949,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_1a949,
    ) -> *mut __Cr_pair_span_const_u8_member_1a949 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ea184 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_f376f,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_f376f,
    ) -> *mut __Cr_pair_span_const_u8_member_f376f {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_eb7b8 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_220ec,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_220ec,
    ) -> *mut __Cr_pair_span_const_u8_member_220ec {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_36c76 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_1bc98,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_1bc98,
    ) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ecfeb {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_span_const_u8_member_022b3,
        __unwrapped_iter: *mut __Cr_pair_span_const_u8_member_022b3,
    ) -> *mut __Cr_pair_span_const_u8_member_022b3 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_pair_string_string_ptr_pair_string_string_ptr_914ea(
        __orig_iter: *mut pair_string_string,
        __unwrapped_iter: *mut pair_string_string,
    ) -> *mut pair_string_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_u32_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut pair_u32_u32, __unwrapped_iter: *mut pair_u32_u32) -> *mut pair_u32_u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_u32_u32(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_0d603 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_fn_void_ptr_0232b,
        __unwrapped_iter: *mut __Cr_pair_fn_void_ptr_0232b,
    ) -> *mut __Cr_pair_fn_void_ptr_0232b {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_usize_const_i8_ptr,
        __unwrapped_iter: *mut pair_usize_const_i8_ptr,
    ) -> *mut pair_usize_const_i8_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_usize_const_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut pair_usize_usize,
        __unwrapped_iter: *mut *mut pair_usize_usize,
    ) -> *mut *mut pair_usize_usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_usize_usize_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5f35 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_Handle_String__Handle_Object,
        __unwrapped_iter: *mut pair_Handle_String__Handle_Object,
    ) -> *mut pair_Handle_String__Handle_Object {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_03e4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_InstanceType_MapRef,
        __unwrapped_iter: *mut pair_InstanceType_MapRef,
    ) -> *mut pair_InstanceType_MapRef {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_InstanceType_MapRef(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0942 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut pair_Tagged_String__i32,
        __unwrapped_iter: *mut *mut pair_Tagged_String__i32,
    ) -> *mut *mut pair_Tagged_String__i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_Tagged_String__i32_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1b02 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut pair_Nestability_unique_ptr_Task,
        __unwrapped_iter: *mut *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut *mut pair_Nestability_unique_ptr_Task {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __to_address_b1ba_pair_Nestability_unique_ptr_Task_ptr_ptr(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_5f66 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_Nestability_unique_ptr_Task,
        __unwrapped_iter: *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut pair_Nestability_unique_ptr_Task {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_Nestability_unique_ptr_Task(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_d87dc {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_fn_void_ptr_b2c61,
        __unwrapped_iter: *mut __Cr_pair_fn_void_ptr_b2c61,
    ) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_pair_fn_void_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __unwrapped_iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
    ) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_fn_void_ptr_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_7e3e0 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_pair_fn_void_ptr_77475,
        __unwrapped_iter: *mut __Cr_pair_fn_void_ptr_77475,
    ) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_shared_ptr_Global_Value_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut shared_ptr_Global_Value,
        __unwrapped_iter: *mut shared_ptr_Global_Value,
    ) -> *mut shared_ptr_Global_Value {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_shared_ptr_Global_Value(__orig_iter)))
    }
}

impl __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut shared_ptr_StackFrame,
        __unwrapped_iter: *mut shared_ptr_StackFrame,
    ) -> *mut shared_ptr_StackFrame {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_shared_ptr_StackFrame(__orig_iter)))
    }
}

impl __unwrap_iter_impl_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_string_ptr_45fe3(
        __orig_iter: *mut string,
        __unwrapped_iter: *mut string,
    ) -> *mut string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut string_view, __unwrapped_iter: *mut string_view) -> *mut string_view {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_string_view(__orig_iter)))
    }
}

impl __unwrap_iter_impl_36e8 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_const_i8_ptr_601b,
        __unwrapped_iter: *mut tuple_const_i8_ptr_601b,
    ) -> *mut tuple_const_i8_ptr_601b {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_b60b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_a30f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_const_i8_ptr_0dbc,
        __unwrapped_iter: *mut tuple_const_i8_ptr_0dbc,
    ) -> *mut tuple_const_i8_ptr_0dbc {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_c41a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_ValueNode_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_ValueNode_ptr_i32,
        __unwrapped_iter: *mut tuple_ValueNode_ptr_i32,
    ) -> *mut tuple_ValueNode_ptr_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_ValueNode_ptr_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_31d6 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_array_PersistentNode_256,
        __unwrapped_iter: *mut unique_ptr_array_PersistentNode_256,
    ) -> *mut unique_ptr_array_PersistentNode_256 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_0238(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_IdleTask_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut unique_ptr_IdleTask,
        __unwrapped_iter: *mut *mut unique_ptr_IdleTask,
    ) -> *mut *mut unique_ptr_IdleTask {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_IdleTask_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_Task_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut __Cr_unique_ptr_Task_abff1,
        __unwrapped_iter: *mut *mut __Cr_unique_ptr_Task_abff1,
    ) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_Task_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_Task_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_unique_ptr_Task_abff1,
        __unwrapped_iter: *mut __Cr_unique_ptr_Task_abff1,
    ) -> *mut __Cr_unique_ptr_Task_abff1 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_Task(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_CpuProfile_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_CpuProfile,
        __unwrapped_iter: *mut unique_ptr_CpuProfile,
    ) -> *mut unique_ptr_CpuProfile {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_CpuProfile(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_HeapSnapshot_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_HeapSnapshot,
        __unwrapped_iter: *mut unique_ptr_HeapSnapshot,
    ) -> *mut unique_ptr_HeapSnapshot {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_HeapSnapshot(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ce33 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut unique_ptr_TurbofanCompilationJob,
        __unwrapped_iter: *mut *mut unique_ptr_TurbofanCompilationJob,
    ) -> *mut *mut unique_ptr_TurbofanCompilationJob {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_edd8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_40df {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut unique_ptr_DelayedEventBase,
        __unwrapped_iter: *mut *mut unique_ptr_DelayedEventBase,
    ) -> *mut *mut unique_ptr_DelayedEventBase {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_DelayedEventBase_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_12fd {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_CompilationEventCallback,
        __unwrapped_iter: *mut unique_ptr_CompilationEventCallback,
    ) -> *mut unique_ptr_CompilationEventCallback {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_276a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9e01 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut unique_ptr_V8ConsoleMessage,
        __unwrapped_iter: *mut *mut unique_ptr_V8ConsoleMessage,
    ) -> *mut *mut unique_ptr_V8ConsoleMessage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_V8ConsoleMessage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_unique_ptr_Inspectable_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_Inspectable,
        __unwrapped_iter: *mut unique_ptr_Inspectable,
    ) -> *mut unique_ptr_Inspectable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_Inspectable(__orig_iter)))
    }
}

impl __unwrap_iter_impl_4eb4 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_HistogramUpdate_4b84,
        __unwrapped_iter: *mut variant_HistogramUpdate_4b84,
    ) -> *mut variant_HistogramUpdate_4b84 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f272(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut vector_u8, __unwrapped_iter: *mut vector_u8) -> *mut vector_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_455a {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut vector_DeserializationUnit,
        __unwrapped_iter: *mut *mut vector_DeserializationUnit,
    ) -> *mut *mut vector_DeserializationUnit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_DeserializationUnit_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut vector_ValueType,
        __unwrapped_iter: *mut vector_ValueType,
    ) -> *mut vector_ValueType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_ValueType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut u8, __unwrapped_iter: *mut u8) -> *mut u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut u32, __unwrapped_iter: *mut u32) -> *mut u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_u32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_usize_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut usize, __unwrapped_iter: *mut *mut usize) -> *mut *mut usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_usize_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_u16_ptr_1_b7db4 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut u16, __unwrapped_iter: *mut u16) -> *mut u16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_u16_u16_ptr_141_82f08(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Allocation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AllocationProfile_Allocation,
        __unwrapped_iter: *mut AllocationProfile_Allocation,
    ) -> *mut AllocationProfile_Allocation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Allocation(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_16c4e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut AllocationProfile_Node,
        __unwrapped_iter: *mut *mut AllocationProfile_Node,
    ) -> *mut *mut AllocationProfile_Node {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Sample_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AllocationProfile_Sample,
        __unwrapped_iter: *mut AllocationProfile_Sample,
    ) -> *mut AllocationProfile_Sample {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Sample(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CpuProfileDeoptFrame_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CpuProfileDeoptFrame,
        __unwrapped_iter: *mut CpuProfileDeoptFrame,
    ) -> *mut CpuProfileDeoptFrame {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CpuProfileDeoptFrame(__orig_iter)))
    }
}

impl __unwrap_iter_impl_UseCounterFeature_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Isolate_UseCounterFeature,
        __unwrapped_iter: *mut Isolate_UseCounterFeature,
    ) -> *mut Isolate_UseCounterFeature {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_UseCounterFeature(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MemoryRange_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut MemoryRange, __unwrapped_iter: *mut MemoryRange) -> *mut MemoryRange {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MemoryRange(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AddressRegion_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AddressRegion,
        __unwrapped_iter: *mut AddressRegion,
    ) -> *mut AddressRegion {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AddressRegion(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9d50 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DiscriminatedUnion_f0d8,
        __unwrapped_iter: *mut DiscriminatedUnion_f0d8,
    ) -> *mut DiscriminatedUnion_f0d8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_4a55(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Vector_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Vector_const_u8,
        __unwrapped_iter: *mut Vector_const_u8,
    ) -> *mut Vector_const_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Vector_const_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PatternItem_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PatternItem, __unwrapped_iter: *mut PatternItem) -> *mut PatternItem {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PatternItem(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PatternMap_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PatternMap, __unwrapped_iter: *mut PatternMap) -> *mut PatternMap {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PatternMap(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AllocationObserverCounter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AllocationCounter_AllocationObserverCounter,
        __unwrapped_iter: *mut AllocationCounter_AllocationObserverCounter,
    ) -> *mut AllocationCounter_AllocationObserverCounter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AllocationObserverCounter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Cluster_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Cluster, __unwrapped_iter: *mut *mut Cluster) -> *mut *mut Cluster {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Cluster_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CodeEntryAndPosition_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CodeEntryAndPosition,
        __unwrapped_iter: *mut CodeEntryAndPosition,
    ) -> *mut CodeEntryAndPosition {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CodeEntryAndPosition(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ContinuationRecord_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ContinuationRecord,
        __unwrapped_iter: *mut ContinuationRecord,
    ) -> *mut ContinuationRecord {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ContinuationRecord(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CoverageBlock_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CoverageBlock,
        __unwrapped_iter: *mut CoverageBlock,
    ) -> *mut CoverageBlock {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CoverageBlock(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SampleInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut CpuProfile_SampleInfo,
        __unwrapped_iter: *mut *mut CpuProfile_SampleInfo,
    ) -> *mut *mut CpuProfile_SampleInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SampleInfo_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DeoptimizationLiteral_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut DeoptimizationLiteral,
        __unwrapped_iter: *mut *mut DeoptimizationLiteral,
    ) -> *mut *mut DeoptimizationLiteral {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DeoptimizationLiteral_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_e4c3 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DirectHandleUnchecked_JSMessageObject,
        __unwrapped_iter: *mut DirectHandleUnchecked_JSMessageObject,
    ) -> *mut DirectHandleUnchecked_JSMessageObject {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_045b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5469 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DirectHandleUnchecked_SourceTextModule,
        __unwrapped_iter: *mut DirectHandleUnchecked_SourceTextModule,
    ) -> *mut DirectHandleUnchecked_SourceTextModule {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1e94(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Flag, __unwrapped_iter: *mut Flag) -> *mut Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FrameSummary_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut FrameSummary, __unwrapped_iter: *mut FrameSummary) -> *mut FrameSummary {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FrameSummary(__orig_iter)))
    }
}

impl __unwrap_iter_impl_GCRootsProvider_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut GCRootsProvider,
        __unwrapped_iter: *mut *mut GCRootsProvider,
    ) -> *mut *mut GCRootsProvider {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_GCRootsProvider_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0945 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Handle_InState_SourceTextModule_5_6,
        __unwrapped_iter: *mut *mut Handle_InState_SourceTextModule_5_6,
    ) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_a8d6(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Handle_TrustedObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Handle_TrustedObject,
        __unwrapped_iter: *mut *mut Handle_TrustedObject,
    ) -> *mut *mut Handle_TrustedObject {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Handle_TrustedObject_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_HeapEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut HeapEntry,
        __unwrapped_iter: *mut *mut HeapEntry,
    ) -> *mut *mut HeapEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HeapEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_HeapGraphEdge_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut HeapGraphEdge,
        __unwrapped_iter: *mut *mut HeapGraphEdge,
    ) -> *mut *mut HeapGraphEdge {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HeapGraphEdge_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_670a {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut HeapObjectAllocationTracker,
        __unwrapped_iter: *mut *mut HeapObjectAllocationTracker,
    ) -> *mut *mut HeapObjectAllocationTracker {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HeapObjectAllocationTracker_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_EntryInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut HeapObjectsMap_EntryInfo,
        __unwrapped_iter: *mut HeapObjectsMap_EntryInfo,
    ) -> *mut HeapObjectsMap_EntryInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_EntryInfo(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LargePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut LargePage,
        __unwrapped_iter: *mut *mut LargePage,
    ) -> *mut *mut LargePage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LargePage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Job_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut LazyCompileDispatcher_Job,
        __unwrapped_iter: *mut *mut LazyCompileDispatcher_Job,
    ) -> *mut *mut LazyCompileDispatcher_Job {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Job_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LocalUnchecked_Message_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut LocalUnchecked_Message,
        __unwrapped_iter: *mut LocalUnchecked_Message,
    ) -> *mut LocalUnchecked_Message {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LocalUnchecked_Message(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LocalUnchecked_Module_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut LocalUnchecked_Module,
        __unwrapped_iter: *mut LocalUnchecked_Module,
    ) -> *mut LocalUnchecked_Module {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LocalUnchecked_Module(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LogEventListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut LogEventListener,
        __unwrapped_iter: *mut *mut LogEventListener,
    ) -> *mut *mut LogEventListener {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LogEventListener_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MachineRepresentation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut MachineRepresentation,
        __unwrapped_iter: *mut MachineRepresentation,
    ) -> *mut MachineRepresentation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MachineRepresentation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MachineType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut MachineType, __unwrapped_iter: *mut MachineType) -> *mut MachineType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MachineType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PooledVirtualMemory_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut MemoryPool_PooledVirtualMemory,
        __unwrapped_iter: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PooledVirtualMemory(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MutablePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut MutablePage,
        __unwrapped_iter: *mut *mut MutablePage,
    ) -> *mut *mut MutablePage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MutablePage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_MutablePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut MutablePage,
        __unwrapped_iter: *const *mut MutablePage,
    ) -> *const *mut MutablePage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MutablePage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_NormalPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut NormalPage,
        __unwrapped_iter: *mut *mut NormalPage,
    ) -> *mut *mut NormalPage {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_PinnedObjectEntry_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut PinnedObjectEntry,
        __unwrapped_iter: *mut PinnedObjectEntry,
    ) -> *mut PinnedObjectEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PinnedObjectEntry(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PooledPage_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PooledPage, __unwrapped_iter: *mut PooledPage) -> *mut PooledPage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PooledPage(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ReadOnlyPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut ReadOnlyPage,
        __unwrapped_iter: *mut *mut ReadOnlyPage,
    ) -> *mut *mut ReadOnlyPage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ReadOnlyPage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ReadOnlyPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut ReadOnlyPage,
        __unwrapped_iter: *const *mut ReadOnlyPage,
    ) -> *const *mut ReadOnlyPage {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ReadOnlyPage_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CompressedEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SafepointTableBuilder_CompressedEntry,
        __unwrapped_iter: *mut *mut SafepointTableBuilder_CompressedEntry,
    ) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CompressedEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_8f31 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SerializeEmbedderFieldsCallback,
        __unwrapped_iter: *mut SerializeEmbedderFieldsCallback,
    ) -> *mut SerializeEmbedderFieldsCallback {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SerializeEmbedderFieldsCallback(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tagged_Context_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Tagged_Context,
        __unwrapped_iter: *mut Tagged_Context,
    ) -> *mut Tagged_Context {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Tagged_Context(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tagged_HeapObject_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Tagged_HeapObject,
        __unwrapped_iter: *mut Tagged_HeapObject,
    ) -> *mut Tagged_HeapObject {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Tagged_HeapObject(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tagged_NativeContext_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Tagged_NativeContext,
        __unwrapped_iter: *mut Tagged_NativeContext,
    ) -> *mut Tagged_NativeContext {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Tagged_NativeContext(__orig_iter)))
    }
}

impl __unwrap_iter_impl_11c6 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut TurbofanCompilationJob,
        __unwrapped_iter: *mut *mut *mut TurbofanCompilationJob,
    ) -> *mut *mut *mut TurbofanCompilationJob {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TurbofanCompilationJob_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TurbofanCompilationJob_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TurbofanCompilationJob,
        __unwrapped_iter: *mut *mut TurbofanCompilationJob,
    ) -> *mut *mut TurbofanCompilationJob {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TurbofanCompilationJob_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Zone_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Zone, __unwrapped_iter: *mut *mut Zone) -> *mut *mut Zone {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Zone_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BasicBlock_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
        __unwrapped_iter: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
    ) -> *mut *mut *mut crate::src::compiler::schedule::BasicBlock {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BasicBlock_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LoopStackEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __unwrapped_iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LoopStackEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ExceptionHandler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
        __unwrapped_iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ExceptionHandler_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_IteratorsStates_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __unwrapped_iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_IteratorsStates_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut CaseInfo, __unwrapped_iter: *mut CaseInfo) -> *mut CaseInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CaseInfo(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DFSStackEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut ControlEquivalence_DFSStackEntry,
        __unwrapped_iter: *mut *mut ControlEquivalence_DFSStackEntry,
    ) -> *mut *mut ControlEquivalence_DFSStackEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DFSStackEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DeoptimizationExit_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut DeoptimizationExit,
        __unwrapped_iter: *mut *mut *mut DeoptimizationExit,
    ) -> *mut *mut *mut DeoptimizationExit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DeoptimizationExit_ptr_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_5919d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut EffectGraphReducer_NodeState,
        __unwrapped_iter: *mut *mut EffectGraphReducer_NodeState,
    ) -> *mut *mut EffectGraphReducer_NodeState {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_6ab33(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_GraphDecorator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut GraphDecorator,
        __unwrapped_iter: *mut *mut GraphDecorator,
    ) -> *mut *mut GraphDecorator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_GraphDecorator_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_a7496 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut GraphReducer_NodeState,
        __unwrapped_iter: *mut *mut GraphReducer_NodeState,
    ) -> *mut *mut GraphReducer_NodeState {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_26254(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_Instruction_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Instruction,
        __unwrapped_iter: *mut *mut Instruction,
    ) -> *mut *mut Instruction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Instruction_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_InstructionOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut InstructionOperand,
        __unwrapped_iter: *mut InstructionOperand,
    ) -> *mut InstructionOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_InstructionOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ScheduleGraphNode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __unwrapped_iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ScheduleGraphNode_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MoveOperands_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut MoveOperands,
        __unwrapped_iter: *mut *mut MoveOperands,
    ) -> *mut *mut MoveOperands {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MoveOperands_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Node_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut Node,
        __unwrapped_iter: *mut *mut *mut Node,
    ) -> *mut *mut *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Node_ptr_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_05ee7 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Node, __unwrapped_iter: *mut *mut Node) -> *mut *mut Node {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const *mut Node, __unwrapped_iter: *const *mut Node) -> *const *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ObjectData_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut ObjectData,
        __unwrapped_iter: *mut *mut ObjectData,
    ) -> *mut *mut ObjectData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ObjectData_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_14cbc {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut RepresentationSelector_NodeState,
        __unwrapped_iter: *mut *mut RepresentationSelector_NodeState,
    ) -> *mut *mut RepresentationSelector_NodeState {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_1897c(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_RpoNumber_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut RpoNumber,
        __unwrapped_iter: *mut *mut RpoNumber,
    ) -> *mut *mut RpoNumber {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_RpoNumber_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TopLevelLiveRange_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TopLevelLiveRange,
        __unwrapped_iter: *mut *mut TopLevelLiveRange,
    ) -> *mut *mut TopLevelLiveRange {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TopLevelLiveRange_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Type, __unwrapped_iter: *mut Type) -> *mut Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Type_Type_ptr_141_ab71a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_UseInterval_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut UseInterval, __unwrapped_iter: *mut UseInterval) -> *mut UseInterval {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_UseInterval(__orig_iter)))
    }
}

impl __unwrap_iter_impl_UsePosition_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut UsePosition,
        __unwrapped_iter: *mut *mut UsePosition,
    ) -> *mut *mut UsePosition {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_UsePosition_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_Block_ptr_ptr_1_b3439 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Block, __unwrapped_iter: *mut *mut Block) -> *mut *mut Block {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Block_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OpIndex_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut OpIndex, __unwrapped_iter: *mut *mut OpIndex) -> *mut *mut OpIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OpIndex_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OpIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut OpIndex, __unwrapped_iter: *mut OpIndex) -> *mut OpIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OpIndex(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_bool_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_bool_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bcc5c(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_228da(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_75fc4(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __unwrapped_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5305d(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5c9f2(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __unwrapped_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_07b33(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
    ) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_48116(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_Type_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_Type_SnapshotData,
    ) -> *mut *mut SnapshotTable_Type_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_84955(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_d119d(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut FieldValuesTable_SnapshotData,
        __unwrapped_iter: *mut *mut FieldValuesTable_SnapshotData,
    ) -> *mut *mut FieldValuesTable_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bd2e4(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_9d60c(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_efda {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_e542(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9e74 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_5ab7(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b50c {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_cf6c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_00ee {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __unwrapped_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_fc66(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b4b9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9222(__orig_iter)))
    }
}

impl __unwrap_iter_impl_66ab {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __unwrapped_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_0068(__orig_iter)))
    }
}

impl __unwrap_iter_impl_7526 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_9c35,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_9c35,
    ) -> *mut *mut SnapshotTableEntry_9c35 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_461a(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6961 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_2236(__orig_iter)))
    }
}

impl __unwrap_iter_impl_235f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_551c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1a3d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_21e2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b5c5 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_35bd(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Case_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SwitchOp_Case,
        __unwrapped_iter: *mut SwitchOp_Case,
    ) -> *mut SwitchOp_Case {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Case(__orig_iter)))
    }
}

impl __unwrap_iter_impl_V_Object_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut V_Object, __unwrapped_iter: *mut V_Object) -> *mut V_Object {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_V_Object(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ShuffleWindow_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
        __unwrapped_iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
    ) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ShuffleWindow(__orig_iter)))
    }
}

impl __unwrap_iter_impl_RegisterInfo_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __unwrapped_iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_RegisterInfo_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BasicBlock_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut BasicBlock,
        __unwrapped_iter: *mut *mut BasicBlock,
    ) -> *mut *mut BasicBlock {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_8f1c4 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut BasicBlock,
        __unwrapped_iter: *const *mut BasicBlock,
    ) -> *const *mut BasicBlock {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_2a18a(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_LoopEffects_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut LoopEffects,
        __unwrapped_iter: *mut *mut *mut LoopEffects,
    ) -> *mut *mut *mut LoopEffects {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LoopEffects_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_HandlerTableEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
        __unwrapped_iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HandlerTableEntry_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_9db0b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut crate::src::maglev::maglev_ir::Node,
        __unwrapped_iter: *mut *mut crate::src::maglev::maglev_ir::Node,
    ) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SpillSlotInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
        __unwrapped_iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    ) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SpillSlotInfo(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SubgraphBase_3fd1_Variable,
        __unwrapped_iter: *mut *mut SubgraphBase_3fd1_Variable,
    ) -> *mut *mut SubgraphBase_3fd1_Variable {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_a2c48(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut SubgraphBase_3fd1_Variable,
        __unwrapped_iter: *const *mut SubgraphBase_3fd1_Variable,
    ) -> *const *mut SubgraphBase_3fd1_Variable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Variable_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ValueNode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut ValueNode,
        __unwrapped_iter: *mut *mut ValueNode,
    ) -> *mut *mut ValueNode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ValueNode_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Interval_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Interval, __unwrapped_iter: *mut Interval) -> *mut Interval {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Interval(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tree_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Tree, __unwrapped_iter: *mut *mut Tree) -> *mut *mut Tree {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Tree_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WeakScriptHandle_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut WeakScriptHandle,
        __unwrapped_iter: *mut WeakScriptHandle,
    ) -> *mut WeakScriptHandle {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WeakScriptHandle(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CallTarget_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut CallTarget, __unwrapped_iter: *mut CallTarget) -> *mut CallTarget {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CallTarget(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CachedDebuggingCode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DebugInfoImpl_CachedDebuggingCode,
        __unwrapped_iter: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CachedDebuggingCode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Value_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DebugSideTable_Entry_Value,
        __unwrapped_iter: *mut DebugSideTable_Entry_Value,
    ) -> *mut DebugSideTable_Entry_Value {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Value_Value_ptr_141_8056b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DeserializationUnit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DeserializationUnit,
        __unwrapped_iter: *mut DeserializationUnit,
    ) -> *mut DeserializationUnit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DeserializationUnit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LiftoffVarState_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut LiftoffVarState,
        __unwrapped_iter: *mut LiftoffVarState,
    ) -> *mut LiftoffVarState {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LiftoffVarState(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ModuleTypeIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ModuleTypeIndex,
        __unwrapped_iter: *mut ModuleTypeIndex,
    ) -> *mut ModuleTypeIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ModuleTypeIndex(__orig_iter)))
    }
}

impl __unwrap_iter_impl_UnpublishedWasmCode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut UnpublishedWasmCode,
        __unwrapped_iter: *mut UnpublishedWasmCode,
    ) -> *mut UnpublishedWasmCode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_UnpublishedWasmCode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ValueKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ValueKind, __unwrapped_iter: *mut ValueKind) -> *mut ValueKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ValueKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ValueType, __unwrapped_iter: *mut ValueType) -> *mut ValueType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ValueType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmCode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WasmCode,
        __unwrapped_iter: *mut *mut WasmCode,
    ) -> *mut *mut WasmCode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmCode_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmCompilationUnit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut WasmCompilationUnit,
        __unwrapped_iter: *mut WasmCompilationUnit,
    ) -> *mut WasmCompilationUnit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmCompilationUnit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut WasmExport, __unwrapped_iter: *mut WasmExport) -> *mut WasmExport {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmExport(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Sampler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Sampler, __unwrapped_iter: *mut *mut Sampler) -> *mut *mut Sampler {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Sampler_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_State_ptr_ptr_1_d35b1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut State, __unwrapped_iter: *mut *mut State) -> *mut *mut State {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_State_ptr_State_ptr_ptr_141_6db37(__orig_iter)))
    }
}

impl __unwrap_iter_impl_String16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut String16, __unwrapped_iter: *mut String16) -> *mut String16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_String16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CachedScript_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
        __unwrapped_iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
    ) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CachedScript_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_HeapSnapshotTask_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
        __unwrapped_iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_HeapSnapshotTask_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ProfileDescriptor_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __unwrapped_iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ProfileDescriptor(__orig_iter)))
    }
}

impl __unwrap_iter_impl_fn_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        __unwrapped_iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_fn(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_fn_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        __unwrapped_iter: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_fn(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_State_ptr_ptr_1_30cbd {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Formatter_State) -> *mut *mut Formatter_State {
        __Cr___to_address_State_ptr_State_ptr_ptr_141_13f60(__i)
    }
}

impl crate::lib::__algorithm::unwrap_iter::__unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_cff50(__i: *mut i8) -> *mut i8 { __Cr___to_address_i8_i8_ptr_141_45058(__i) }
}

impl __Cr___unwrap_iter_impl_u16_ptr_1_5760b {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut u16) -> *mut u16 { __Cr___to_address_u16_u16_ptr_141_9f086(__i) }
}

impl __unwrap_iter_impl_const_bool_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const bool) -> *const bool { __to_address_const_bool(__i) }
}

impl __unwrap_iter_impl_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const i8) -> *mut *const i8 {
        __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_c8a3c(__i)
    }
}

impl __unwrap_iter_impl_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_ptr_ff694(__i: *const *const i8) -> *const *const i8 {
        __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_u16_ptr_1_79368 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const u16) -> *const u16 { __Cr___to_address_const_u16_u16_ptr_141_9444a(__i) }
}

impl __unwrap_iter_impl_const_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const f64) -> *const f64 { __to_address_const_f64(__i) }
}

impl __unwrap_iter_impl_const_f32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const f32) -> *const f32 { __to_address_const_f32(__i) }
}

impl __unwrap_iter_impl_const_UnicodeString_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const UnicodeString) -> *const UnicodeString { __to_address_const_UnicodeString(__i) }
}

impl __unwrap_iter_impl_const_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const i32) -> *const i32 { __to_address_const_i32(__i) }
}

impl __unwrap_iter_impl_const_csub_match_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const csub_match) -> *const csub_match { __to_address_const_csub_match(__i) }
}

impl __unwrap_iter_impl_const_pair_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_i32_i32) -> *const pair_i32_i32 { __to_address_const_pair_i32_i32(__i) }
}

impl __unwrap_iter_impl_9dcf {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_span_const_u8_span_const_u8) -> *const pair_span_const_u8_span_const_u8 {
        __to_address_1ae0(__i)
    }
}

impl __unwrap_iter_impl_65c2 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_5423f,
    ) -> *const __Cr_pair_span_const_u8_member_5423f {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_de40b(__i)
    }
}

impl __unwrap_iter_impl_5400 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_1a949,
    ) -> *const __Cr_pair_span_const_u8_member_1a949 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_c2fa6(__i)
    }
}

impl __unwrap_iter_impl_b17b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_f376f,
    ) -> *const __Cr_pair_span_const_u8_member_f376f {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_13fc1(__i)
    }
}

impl __unwrap_iter_impl_279c {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_220ec,
    ) -> *const __Cr_pair_span_const_u8_member_220ec {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_77e8c(__i)
    }
}

impl __unwrap_iter_impl_cafa {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_1bc98,
    ) -> *const __Cr_pair_span_const_u8_member_1bc98 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_81c4b(__i)
    }
}

impl __unwrap_iter_impl_e949 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_pair_span_const_u8_member_022b3,
    ) -> *const __Cr_pair_span_const_u8_member_022b3 {
        __Cr___to_address_const_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_413bc(__i)
    }
}

impl __unwrap_iter_impl_const_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_pair_string_string_ptr_cf9cb(
        __i: *const pair_string_string,
    ) -> *const pair_string_string {
        __to_address_const_pair_string_string(__i)
    }
}

impl __unwrap_iter_impl_ae46 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_usize_const_i8_ptr) -> *const pair_usize_const_i8_ptr {
        __to_address_const_pair_usize_const_i8_ptr(__i)
    }
}

impl __unwrap_iter_impl_a213 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_Handle_String__Handle_Object) -> *const pair_Handle_String__Handle_Object {
        __to_address_0a08(__i)
    }
}

impl __unwrap_iter_impl_const_pair_fn_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const __Cr_pair_fn_void_ptr_77475) -> *const __Cr_pair_fn_void_ptr_77475 {
        __to_address_const_pair_fn_void_ptr(__i)
    }
}

impl __unwrap_iter_impl_e4d9 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const shared_ptr_Global_Value) -> *const shared_ptr_Global_Value {
        __to_address_const_shared_ptr_Global_Value(__i)
    }
}

impl __unwrap_iter_impl_bd3a {
    #[inline]
    pub unsafe fn __unwrap(__i: *const shared_ptr_StackFrame) -> *const shared_ptr_StackFrame {
        __to_address_const_shared_ptr_StackFrame(__i)
    }
}

impl __unwrap_iter_impl_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_3fc35(__i: *const string) -> *const string { __to_address_const_string(__i) }
}

impl __unwrap_iter_impl_effb {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_const_i8_ptr_601b) -> *const tuple_const_i8_ptr_601b {
        __to_address_4ac8(__i)
    }
}

impl __unwrap_iter_impl_9f6b {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_const_i8_ptr_0dbc) -> *const tuple_const_i8_ptr_0dbc {
        __to_address_b34f(__i)
    }
}

impl __unwrap_iter_impl_const_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const vector_u8) -> *const vector_u8 { __to_address_const_vector_u8(__i) }
}

impl __unwrap_iter_impl_const_vector_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const vector_ValueType) -> *const vector_ValueType {
        __to_address_const_vector_ValueType(__i)
    }
}

impl __unwrap_iter_impl_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const u8) -> *const u8 { __to_address_const_u8(__i) }
}

impl __unwrap_iter_impl_const_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const u32) -> *const u32 { __to_address_const_u32(__i) }
}

impl __unwrap_iter_impl_const_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const usize) -> *const usize { __to_address_const_usize(__i) }
}

impl __Cr___unwrap_iter_impl_const_u16_ptr_1_a48b5 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const u16) -> *const u16 { __Cr___to_address_const_u16_u16_ptr_141_a1ae0(__i) }
}

impl __unwrap_iter_impl_const_Allocation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AllocationProfile_Allocation) -> *const AllocationProfile_Allocation {
        __to_address_const_Allocation(__i)
    }
}

impl __unwrap_iter_impl_const_Sample_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AllocationProfile_Sample) -> *const AllocationProfile_Sample {
        __to_address_const_Sample(__i)
    }
}

impl __unwrap_iter_impl_const_CpuProfileDeoptFrame_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CpuProfileDeoptFrame) -> *const CpuProfileDeoptFrame {
        __to_address_const_CpuProfileDeoptFrame(__i)
    }
}

impl __unwrap_iter_impl_const_UseCounterFeature_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Isolate_UseCounterFeature) -> *const Isolate_UseCounterFeature {
        __to_address_const_UseCounterFeature(__i)
    }
}

impl __unwrap_iter_impl_f3b5 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DiscriminatedUnion_f0d8) -> *const DiscriminatedUnion_f0d8 {
        __to_address_16f2(__i)
    }
}

impl __unwrap_iter_impl_const_PatternItem_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const PatternItem) -> *const PatternItem { __to_address_const_PatternItem(__i) }
}

impl __unwrap_iter_impl_const_PatternMap_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const PatternMap) -> *const PatternMap { __to_address_const_PatternMap(__i) }
}

impl __unwrap_iter_impl_const_CodeEntryAndPosition_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CodeEntryAndPosition) -> *const CodeEntryAndPosition {
        __to_address_const_CodeEntryAndPosition(__i)
    }
}

impl __unwrap_iter_impl_const_CoverageBlock_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CoverageBlock) -> *const CoverageBlock { __to_address_const_CoverageBlock(__i) }
}

impl __unwrap_iter_impl_e3d9 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const DirectHandleUnchecked_JSMessageObject,
    ) -> *const DirectHandleUnchecked_JSMessageObject {
        __to_address_7f44(__i)
    }
}

impl __unwrap_iter_impl_6ea7 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const DirectHandleUnchecked_SourceTextModule,
    ) -> *const DirectHandleUnchecked_SourceTextModule {
        __to_address_47ec(__i)
    }
}

impl __unwrap_iter_impl_10d2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const LocalUnchecked_Message) -> *const LocalUnchecked_Message {
        __to_address_const_LocalUnchecked_Message(__i)
    }
}

impl __unwrap_iter_impl_b059 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const LocalUnchecked_Module) -> *const LocalUnchecked_Module {
        __to_address_const_LocalUnchecked_Module(__i)
    }
}

impl __unwrap_iter_impl_ecdf {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MachineRepresentation) -> *const MachineRepresentation {
        __to_address_const_MachineRepresentation(__i)
    }
}

impl __unwrap_iter_impl_const_MachineType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MachineType) -> *const MachineType { __to_address_const_MachineType(__i) }
}

impl __unwrap_iter_impl_const_PinnedObjectEntry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const PinnedObjectEntry) -> *const PinnedObjectEntry {
        __to_address_const_PinnedObjectEntry(__i)
    }
}

impl __unwrap_iter_impl_85cf {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SerializeEmbedderFieldsCallback) -> *const SerializeEmbedderFieldsCallback {
        __to_address_93d3(__i)
    }
}

impl __unwrap_iter_impl_const_SpeculationMode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SpeculationMode) -> *const SpeculationMode {
        __to_address_const_SpeculationMode(__i)
    }
}

impl __unwrap_iter_impl_const_Tagged_Context_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Tagged_Context) -> *const Tagged_Context {
        __to_address_const_Tagged_Context(__i)
    }
}

impl __unwrap_iter_impl_const_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CaseInfo) -> *const CaseInfo { __to_address_const_CaseInfo(__i) }
}

impl __unwrap_iter_impl_CompilationDependency_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const CompilationDependency) -> *mut *const CompilationDependency {
        __to_address_const_CompilationDependency_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_MapRef_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MapRef) -> *const MapRef { __to_address_const_MapRef(__i) }
}

impl __unwrap_iter_impl_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Type) -> *const Type { __Cr___to_address_const_Type_Type_ptr_141_f20ba(__i) }
}

impl __Cr___unwrap_iter_impl_Block_ptr_ptr_1_1654f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const Block) -> *mut *const Block { __to_address_const_Block_ptr(__i) }
}

impl __unwrap_iter_impl_const_OpIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const OpIndex) -> *const OpIndex { __to_address_const_OpIndex(__i) }
}

impl __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_23c55 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *const BasicBlock) -> *const *const BasicBlock {
        __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f(__i)
    }
}

impl __unwrap_iter_impl_const_Interval_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Interval) -> *const Interval { __to_address_const_Interval(__i) }
}

impl __unwrap_iter_impl_const_CanonicalValueType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CanonicalValueType) -> *const CanonicalValueType {
        __to_address_const_CanonicalValueType(__i)
    }
}

impl __unwrap_iter_impl_const_ModuleTypeIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ModuleTypeIndex) -> *const ModuleTypeIndex {
        __to_address_const_ModuleTypeIndex(__i)
    }
}

impl __unwrap_iter_impl_const_CanonicalType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const TypeCanonicalizer_CanonicalType) -> *const TypeCanonicalizer_CanonicalType {
        __to_address_const_CanonicalType(__i)
    }
}

impl __unwrap_iter_impl_const_ValueKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ValueKind) -> *const ValueKind { __to_address_const_ValueKind(__i) }
}

impl __unwrap_iter_impl_const_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ValueType) -> *const ValueType { __to_address_const_ValueType(__i) }
}

impl __unwrap_iter_impl_const_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WasmExport) -> *const WasmExport { __to_address_const_WasmExport(__i) }
}

impl __unwrap_iter_impl_const_String16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const String16) -> *const String16 { __to_address_const_String16(__i) }
}

impl __unwrap_iter_impl_BasePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut BasePage) -> *mut *mut BasePage { __to_address_BasePage_ptr(__i) }
}

impl __unwrap_iter_impl_3ef4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BasicPersistent_MicrotaskQueue_1c92) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
        __to_address_9a5c(__i)
    }
}

impl __unwrap_iter_impl_HeapBase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut HeapBase) -> *mut *mut HeapBase { __to_address_HeapBase_ptr(__i) }
}

impl __unwrap_iter_impl_MoveListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut MoveListener) -> *mut *mut MoveListener { __to_address_MoveListener_ptr(__i) }
}

impl __unwrap_iter_impl_PreFinalizer_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PreFinalizer) -> *mut PreFinalizer { __to_address_PreFinalizer(__i) }
}

impl __unwrap_iter_impl_AllocationObserver_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut StatsCollector_AllocationObserver,
    ) -> *mut *mut StatsCollector_AllocationObserver {
        __to_address_AllocationObserver_ptr(__i)
    }
}

impl __unwrap_iter_impl_6c9a {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        __to_address_0892(__i)
    }
}

impl __unwrap_iter_impl_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut f64) -> *mut f64 { __to_address_f64(__i) }
}

impl __unwrap_iter_impl_f32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut f32) -> *mut f32 { __to_address_f32(__i) }
}

impl __unwrap_iter_impl_UnicodeString_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut UnicodeString) -> *mut UnicodeString { __to_address_UnicodeString(__i) }
}

impl __unwrap_iter_impl_i32_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut i32) -> *mut *mut i32 { __to_address_i32_ptr(__i) }
}

impl __unwrap_iter_impl_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut i32) -> *mut i32 { __to_address_i32(__i) }
}

impl __unwrap_iter_impl_isize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut isize) -> *mut isize { __to_address_isize(__i) }
}

impl __unwrap_iter_impl_i16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut i16) -> *mut i16 { __to_address_i16(__i) }
}

impl __unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut i8) -> *mut i8 { __Cr___to_address_i8_i8_ptr_141_6f51d(__i) }
}

impl __unwrap_iter_impl___state_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut __state_i8) -> *mut *mut __state_i8 { __to_address___state_i8_ptr(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Entry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_Entry_ptr_8e023) -> *mut FastIterateArray_Entry {
        __to_address___wrap_iter_Entry_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_i8_ptr) -> *mut i8 { __to_address___wrap_iter_i8_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_i8_ptr) -> *const i8 { __to_address___wrap_iter_const_i8_ptr_0(__i) }
}

impl __unwrap_iter_impl_730f {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_HeapObjectHeader_ptr_ptr) -> *const *const HeapObjectHeader {
        __to_address_7c1a(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_i32_ptr) -> *const i32 {
        __to_address___wrap_iter_const_i32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_66a5 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_6549) -> *const pair_span_const_u8_span_const_u8 { __to_address_4be7(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap___wrap_iter_const_string_ptr_a2fa3(__i: __wrap_iter_const_string_ptr) -> *const string {
        __to_address___wrap_iter_const_string_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_5a24 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_string_view_ptr) -> *const string_view { __to_address_2588(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_u8_ptr) -> *const u8 { __to_address___wrap_iter_const_u8_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_u32_ptr) -> *const u32 {
        __to_address___wrap_iter_const_u32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_usize_ptr) -> *const usize {
        __to_address___wrap_iter_const_usize_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_u16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_const_u16_ptr_b8fd7) -> *const u16 {
        __to_address___wrap_iter_const_u16_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_544d {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_769d) -> *const DiscriminatedUnion_f0d8 { __to_address_bc04(__i) }
}

impl __unwrap_iter_impl_4237 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_e13a) -> *mut *const TemplateHashMapEntry_d008 { __to_address_5cfb(__i) }
}

impl __unwrap_iter_impl_b94e {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ExternalPointerTag_ptr) -> *const ExternalPointerTag {
        __to_address_7c9d(__i)
    }
}

impl __unwrap_iter_impl_ad8c {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_CompilationDependency_ptr_ptr) -> *mut *const CompilationDependency {
        __to_address_b009(__i)
    }
}

impl __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_387a3 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_const_Kind_ptr_15281) -> *const Simd128BinopOp_Kind {
        __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_fe8d2(__i)
    }
}

impl __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_6cf22 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_const_Kind_ptr_d300a) -> *const Simd128UnaryOp_Kind {
        __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_61957(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_BasePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_BasePage_ptr_ptr) -> *mut *mut BasePage {
        __to_address___wrap_iter_BasePage_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_13aa {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_BasePage_ptr_ptr) -> *const *mut BasePage { __to_address_4678(__i) }
}

impl __unwrap_iter_impl___wrap_iter_HeapBase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_HeapBase_ptr_ptr) -> *mut *mut HeapBase {
        __to_address___wrap_iter_HeapBase_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_d2c1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_MoveListener_ptr_ptr) -> *mut *mut MoveListener { __to_address_70fc(__i) }
}

impl __unwrap_iter_impl_3981 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_AllocationObserver_ptr_ptr) -> *mut *mut StatsCollector_AllocationObserver {
        __to_address_1ae3(__i)
    }
}

impl __unwrap_iter_impl_9597 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_9cd7) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        __to_address_0074(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_f64_ptr) -> *mut f64 { __to_address___wrap_iter_f64_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_f32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_f32_ptr) -> *mut f32 { __to_address___wrap_iter_f32_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_i32_ptr) -> *mut i32 { __to_address___wrap_iter_i32_ptr_0(__i) }
}

impl __unwrap_iter_impl_d6b0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_14cf) -> *mut pair_const_void_ptr_const_void_ptr { __to_address_a4cd(__i) }
}

impl __unwrap_iter_impl_b910 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_0d59) -> *mut pair_span_const_u8_span_const_u8 { __to_address_e34e(__i) }
}

impl __unwrap_iter_impl_fd06 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_ed40) -> *mut pair_span_const_u8_f2cd { __to_address_d090(__i) }
}

impl __unwrap_iter_impl___wrap_iter_pair_usize_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_usize_u32_ptr) -> *mut pair_usize_u32 {
        __to_address___wrap_iter_pair_usize_u32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_9a4e {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_usize_usize_ptr) -> *mut pair_usize_usize { __to_address_2a6a(__i) }
}

impl __unwrap_iter_impl_a91f {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_usize_NormalPage_ptr_ptr) -> *mut pair_usize_NormalPage_ptr {
        __to_address_0a16(__i)
    }
}

impl __unwrap_iter_impl_8e3c {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_2cb0) -> *mut pair_String16_5977 { __to_address_fca1(__i) }
}

impl __unwrap_iter_impl_75ce {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __to_address_6c2f(__i)
    }
}

impl __unwrap_iter_impl_f5d6 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __to_address_cdd5(__i)
    }
}

impl __unwrap_iter_impl_fccb {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    ) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        __to_address_43e8(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap___wrap_iter_string_ptr_c1ade(__i: __wrap_iter_string_ptr) -> *mut string {
        __to_address___wrap_iter_string_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_80be {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_unique_ptr_WasmCode_ptr) -> *mut unique_ptr_WasmCode {
        __to_address_e772(__i)
    }
}

impl __unwrap_iter_impl_db0d {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_545b) -> *mut variant_HistogramUpdate_4b84 { __to_address_5253(__i) }
}

impl __unwrap_iter_impl___wrap_iter_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_u8_ptr) -> *mut u8 { __to_address___wrap_iter_u8_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_u32_ptr) -> *mut u32 { __to_address___wrap_iter_u32_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_usize_ptr) -> *mut usize { __to_address___wrap_iter_usize_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_MemoryRange_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_MemoryRange_ptr) -> *mut MemoryRange {
        __to_address___wrap_iter_MemoryRange_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_AddressRegion_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_AddressRegion_ptr) -> *mut AddressRegion {
        __to_address___wrap_iter_AddressRegion_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_8214 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_SharedFunctionInfoAndCount_ptr) -> *mut SharedFunctionInfoAndCount {
        __to_address_5361(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_BreakLocation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_BreakLocation_ptr_0e1bb) -> *mut BreakLocation {
        __to_address___wrap_iter_BreakLocation_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_fdff {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_BuiltinDensitySlot_ptr) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        __to_address_871a(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Cluster_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Cluster_ptr_ptr) -> *mut *mut Cluster {
        __to_address___wrap_iter_Cluster_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_CoverageBlock_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_CoverageBlock_ptr) -> *mut CoverageBlock {
        __to_address___wrap_iter_CoverageBlock_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_6947 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_dceb) -> *mut *mut HeapObjectAllocationTracker { __to_address_5bdd(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Isolate_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Isolate_ptr_ptr) -> *mut *mut Isolate {
        __to_address___wrap_iter_Isolate_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Job_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Job_ptr_ptr) -> *mut *mut LazyCompileDispatcher_Job {
        __to_address___wrap_iter_Job_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_db96 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_LogEventListener_ptr_ptr) -> *mut *mut LogEventListener {
        __to_address_c26c(__i)
    }
}

impl __unwrap_iter_impl_da4e {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_MutablePage_ptr_ptr) -> *mut *mut MutablePage { __to_address_f530(__i) }
}

impl __unwrap_iter_impl___wrap_iter_NormalPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d) -> *mut *mut NormalPage {
        __to_address___wrap_iter_NormalPage_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_14f0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_NumberFormatSpan_ptr) -> *mut NumberFormatSpan { __to_address_d8f7(__i) }
}

impl __unwrap_iter_impl___wrap_iter_ObjectData_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_ObjectData_ptr) -> *mut ObjectStats_ObjectData {
        __to_address___wrap_iter_ObjectData_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_5ea0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Tagged_HeapObject_ptr) -> *mut Tagged_HeapObject { __to_address_cfb2(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Variable_ptr_ptr) -> *mut *mut Variable {
        __to_address___wrap_iter_Variable_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Zone_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Zone_ptr_ptr) -> *mut *mut Zone {
        __to_address___wrap_iter_Zone_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_CaseInfo_ptr) -> *mut CaseInfo {
        __to_address___wrap_iter_CaseInfo_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_90de {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ValueNode_ptr_ptr) -> *const *mut ValueNode { __to_address_587b(__i) }
}

impl __unwrap_iter_impl___wrap_iter_WasmCode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmCode_ptr_ptr) -> *mut *mut WasmCode {
        __to_address___wrap_iter_WasmCode_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_5ada {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmCompilationUnit_ptr) -> *mut WasmCompilationUnit {
        __to_address_ea75(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmExport_ptr) -> *mut WasmExport {
        __to_address___wrap_iter_WasmExport_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Sampler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Sampler_ptr_ptr) -> *mut *mut Sampler {
        __to_address___wrap_iter_Sampler_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_String16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_String16_ptr) -> *mut String16 {
        __to_address___wrap_iter_String16_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_e8d6 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __wrap_iter_HeapSnapshotTask_ptr_ptr,
    ) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        __to_address_9792(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_fn_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __wrap_iter_fn_ptr,
    ) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __to_address___wrap_iter_fn_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_csub_match_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut csub_match) -> *mut csub_match { __to_address_csub_match(__i) }
}

impl __unwrap_iter_impl_0776 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut pair_const_PendingAssessment_ptr_i32,
    ) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        __to_address_d3a0(__i)
    }
}

impl __unwrap_iter_impl_pair_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_i32_i32) -> *mut pair_i32_i32 { __to_address_pair_i32_i32(__i) }
}

impl __unwrap_iter_impl_pair_i32_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_i32_usize) -> *mut pair_i32_usize { __to_address_pair_i32_usize(__i) }
}

impl __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_i32_Node_ptr) -> *mut pair_i32_Node_ptr {
        __to_address_pair_i32_Node_ptr(__i)
    }
}

impl __unwrap_iter_impl_15d1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut pair_i32_V8StackTraceId) -> *mut *mut pair_i32_V8StackTraceId {
        __to_address_pair_i32_V8StackTraceId_ptr(__i)
    }
}

impl __unwrap_iter_impl_d102 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_span_const_u8_span_const_u8) -> *mut pair_span_const_u8_span_const_u8 {
        __to_address_pair_span_const_u8_span_const_u8(__i)
    }
}

impl __unwrap_iter_impl_0fd8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd { __to_address_7d77(__i) }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_88561 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_5423f,
    ) -> *mut __Cr_pair_span_const_u8_member_5423f {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_b62d9(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_421bc {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_1a949,
    ) -> *mut __Cr_pair_span_const_u8_member_1a949 {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_4fd8d(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ea184 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_f376f,
    ) -> *mut __Cr_pair_span_const_u8_member_f376f {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_bb36e(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_eb7b8 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_220ec,
    ) -> *mut __Cr_pair_span_const_u8_member_220ec {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_38376(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_36c76 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_1bc98,
    ) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_127cb(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ecfeb {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut __Cr_pair_span_const_u8_member_022b3,
    ) -> *mut __Cr_pair_span_const_u8_member_022b3 {
        __Cr___to_address_pair_span_const_u8_member_pair_span_const_u8_member_ptr_141_7b86b(__i)
    }
}

impl __unwrap_iter_impl_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_pair_string_string_ptr_1feec(__i: *mut pair_string_string) -> *mut pair_string_string {
        __to_address_pair_string_string(__i)
    }
}

impl __unwrap_iter_impl_pair_u32_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_u32_u32) -> *mut pair_u32_u32 { __to_address_pair_u32_u32(__i) }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_0d603 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut __Cr_pair_fn_void_ptr_0232b) -> *mut __Cr_pair_fn_void_ptr_0232b {
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_f6ffd(__i)
    }
}

impl __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_usize_const_i8_ptr) -> *mut pair_usize_const_i8_ptr {
        __to_address_pair_usize_const_i8_ptr(__i)
    }
}

impl __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut pair_usize_usize) -> *mut *mut pair_usize_usize {
        __to_address_pair_usize_usize_ptr(__i)
    }
}

impl __unwrap_iter_impl_5f35 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_Handle_String__Handle_Object) -> *mut pair_Handle_String__Handle_Object {
        __to_address_03e4(__i)
    }
}

impl __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_InstanceType_MapRef) -> *mut pair_InstanceType_MapRef {
        __to_address_pair_InstanceType_MapRef(__i)
    }
}

impl __unwrap_iter_impl_0942 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut pair_Tagged_String__i32) -> *mut *mut pair_Tagged_String__i32 {
        __to_address_pair_Tagged_String__i32_ptr(__i)
    }
}

impl __unwrap_iter_impl_1b02 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut *mut pair_Nestability_unique_ptr_Task {
        __to_address_b1ba_pair_Nestability_unique_ptr_Task_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_5f66 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_Nestability_unique_ptr_Task) -> *mut pair_Nestability_unique_ptr_Task {
        __to_address_pair_Nestability_unique_ptr_Task(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_d87dc {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut __Cr_pair_fn_void_ptr_b2c61) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(__i)
    }
}

impl __unwrap_iter_impl_pair_fn_void_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut __Cr_pair_fn_void_ptr_77475) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
        __to_address_pair_fn_void_ptr_ptr(__i)
    }
}

impl __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_7e3e0 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut __Cr_pair_fn_void_ptr_77475) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(__i)
    }
}

impl __unwrap_iter_impl_shared_ptr_Global_Value_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut shared_ptr_Global_Value) -> *mut shared_ptr_Global_Value {
        __to_address_shared_ptr_Global_Value(__i)
    }
}

impl __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut shared_ptr_StackFrame) -> *mut shared_ptr_StackFrame {
        __to_address_shared_ptr_StackFrame(__i)
    }
}

impl __unwrap_iter_impl_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_7e4c4(__i: *mut string) -> *mut string { __to_address_string(__i) }
}

impl __unwrap_iter_impl_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut string_view) -> *mut string_view { __to_address_string_view(__i) }
}

impl __unwrap_iter_impl_36e8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_const_i8_ptr_601b) -> *mut tuple_const_i8_ptr_601b { __to_address_b60b(__i) }
}

impl __unwrap_iter_impl_a30f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_const_i8_ptr_0dbc) -> *mut tuple_const_i8_ptr_0dbc { __to_address_c41a(__i) }
}

impl __unwrap_iter_impl_tuple_ValueNode_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_ValueNode_ptr_i32) -> *mut tuple_ValueNode_ptr_i32 {
        __to_address_tuple_ValueNode_ptr_i32(__i)
    }
}

impl __unwrap_iter_impl_31d6 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_array_PersistentNode_256) -> *mut unique_ptr_array_PersistentNode_256 {
        __to_address_0238(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_IdleTask_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut unique_ptr_IdleTask) -> *mut *mut unique_ptr_IdleTask {
        __to_address_unique_ptr_IdleTask_ptr(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_Task_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut __Cr_unique_ptr_Task_abff1) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
        __to_address_unique_ptr_Task_ptr(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_Task_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut __Cr_unique_ptr_Task_abff1) -> *mut __Cr_unique_ptr_Task_abff1 {
        __to_address_unique_ptr_Task(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_CpuProfile_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_CpuProfile) -> *mut unique_ptr_CpuProfile {
        __to_address_unique_ptr_CpuProfile(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_HeapSnapshot_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_HeapSnapshot) -> *mut unique_ptr_HeapSnapshot {
        __to_address_unique_ptr_HeapSnapshot(__i)
    }
}

impl __unwrap_iter_impl_ce33 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut unique_ptr_TurbofanCompilationJob,
    ) -> *mut *mut unique_ptr_TurbofanCompilationJob {
        __to_address_edd8(__i)
    }
}

impl __unwrap_iter_impl_40df {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut unique_ptr_DelayedEventBase) -> *mut *mut unique_ptr_DelayedEventBase {
        __to_address_unique_ptr_DelayedEventBase_ptr(__i)
    }
}

impl __unwrap_iter_impl_12fd {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_CompilationEventCallback) -> *mut unique_ptr_CompilationEventCallback {
        __to_address_276a(__i)
    }
}

impl __unwrap_iter_impl_9e01 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut unique_ptr_V8ConsoleMessage) -> *mut *mut unique_ptr_V8ConsoleMessage {
        __to_address_unique_ptr_V8ConsoleMessage_ptr(__i)
    }
}

impl __unwrap_iter_impl_unique_ptr_Inspectable_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_Inspectable) -> *mut unique_ptr_Inspectable {
        __to_address_unique_ptr_Inspectable(__i)
    }
}

impl __unwrap_iter_impl_4eb4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_HistogramUpdate_4b84) -> *mut variant_HistogramUpdate_4b84 {
        __to_address_f272(__i)
    }
}

impl __unwrap_iter_impl_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut vector_u8) -> *mut vector_u8 { __to_address_vector_u8(__i) }
}

impl __unwrap_iter_impl_455a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut vector_DeserializationUnit) -> *mut *mut vector_DeserializationUnit {
        __to_address_vector_DeserializationUnit_ptr(__i)
    }
}

impl __unwrap_iter_impl_vector_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut vector_ValueType) -> *mut vector_ValueType { __to_address_vector_ValueType(__i) }
}

impl __unwrap_iter_impl_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut u8) -> *mut u8 { __to_address_u8(__i) }
}

impl __unwrap_iter_impl_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut u32) -> *mut u32 { __to_address_u32(__i) }
}

impl __unwrap_iter_impl_usize_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut usize) -> *mut *mut usize { __to_address_usize_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_u16_ptr_1_b7db4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut u16) -> *mut u16 { __Cr___to_address_u16_u16_ptr_141_82f08(__i) }
}

impl __unwrap_iter_impl_Allocation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AllocationProfile_Allocation) -> *mut AllocationProfile_Allocation {
        __to_address_Allocation(__i)
    }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_16c4e {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut AllocationProfile_Node) -> *mut *mut AllocationProfile_Node {
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__i)
    }
}

impl __unwrap_iter_impl_Sample_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AllocationProfile_Sample) -> *mut AllocationProfile_Sample {
        __to_address_Sample(__i)
    }
}

impl __unwrap_iter_impl_CpuProfileDeoptFrame_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CpuProfileDeoptFrame) -> *mut CpuProfileDeoptFrame {
        __to_address_CpuProfileDeoptFrame(__i)
    }
}

impl __unwrap_iter_impl_UseCounterFeature_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Isolate_UseCounterFeature) -> *mut Isolate_UseCounterFeature {
        __to_address_UseCounterFeature(__i)
    }
}

impl __unwrap_iter_impl_MemoryRange_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MemoryRange) -> *mut MemoryRange { __to_address_MemoryRange(__i) }
}

impl __unwrap_iter_impl_AddressRegion_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AddressRegion) -> *mut AddressRegion { __to_address_AddressRegion(__i) }
}

impl __unwrap_iter_impl_9d50 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DiscriminatedUnion_f0d8) -> *mut DiscriminatedUnion_f0d8 { __to_address_4a55(__i) }
}

impl __unwrap_iter_impl_Vector_const_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Vector_const_u8) -> *mut Vector_const_u8 { __to_address_Vector_const_u8(__i) }
}

impl __unwrap_iter_impl_PatternItem_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PatternItem) -> *mut PatternItem { __to_address_PatternItem(__i) }
}

impl __unwrap_iter_impl_PatternMap_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PatternMap) -> *mut PatternMap { __to_address_PatternMap(__i) }
}

impl __unwrap_iter_impl_AllocationObserverCounter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut AllocationCounter_AllocationObserverCounter,
    ) -> *mut AllocationCounter_AllocationObserverCounter {
        __to_address_AllocationObserverCounter(__i)
    }
}

impl __unwrap_iter_impl_Cluster_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Cluster) -> *mut *mut Cluster { __to_address_Cluster_ptr(__i) }
}

impl __unwrap_iter_impl_CodeEntryAndPosition_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CodeEntryAndPosition) -> *mut CodeEntryAndPosition {
        __to_address_CodeEntryAndPosition(__i)
    }
}

impl __unwrap_iter_impl_ContinuationRecord_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ContinuationRecord) -> *mut ContinuationRecord {
        __to_address_ContinuationRecord(__i)
    }
}

impl __unwrap_iter_impl_CoverageBlock_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CoverageBlock) -> *mut CoverageBlock { __to_address_CoverageBlock(__i) }
}

impl __unwrap_iter_impl_SampleInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut CpuProfile_SampleInfo) -> *mut *mut CpuProfile_SampleInfo {
        __to_address_SampleInfo_ptr(__i)
    }
}

impl __unwrap_iter_impl_DeoptimizationLiteral_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut DeoptimizationLiteral) -> *mut *mut DeoptimizationLiteral {
        __to_address_DeoptimizationLiteral_ptr(__i)
    }
}

impl __unwrap_iter_impl_e4c3 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut DirectHandleUnchecked_JSMessageObject,
    ) -> *mut DirectHandleUnchecked_JSMessageObject {
        __to_address_045b(__i)
    }
}

impl __unwrap_iter_impl_5469 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut DirectHandleUnchecked_SourceTextModule,
    ) -> *mut DirectHandleUnchecked_SourceTextModule {
        __to_address_1e94(__i)
    }
}

impl __unwrap_iter_impl_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Flag) -> *mut Flag { __to_address_Flag(__i) }
}

impl __unwrap_iter_impl_FrameSummary_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FrameSummary) -> *mut FrameSummary { __to_address_FrameSummary(__i) }
}

impl __unwrap_iter_impl_GCRootsProvider_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut GCRootsProvider) -> *mut *mut GCRootsProvider {
        __to_address_GCRootsProvider_ptr(__i)
    }
}

impl __unwrap_iter_impl_0945 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut Handle_InState_SourceTextModule_5_6,
    ) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        __to_address_a8d6(__i)
    }
}

impl __unwrap_iter_impl_Handle_String__ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Handle_String_) -> *mut Handle_String_ { __to_address_Handle_String_(__i) }
}

impl __unwrap_iter_impl_Handle_TrustedObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Handle_TrustedObject) -> *mut *mut Handle_TrustedObject {
        __to_address_Handle_TrustedObject_ptr(__i)
    }
}

impl __unwrap_iter_impl_HeapEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut HeapEntry) -> *mut *mut HeapEntry { __to_address_HeapEntry_ptr(__i) }
}

impl __unwrap_iter_impl_HeapGraphEdge_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut HeapGraphEdge) -> *mut *mut HeapGraphEdge {
        __to_address_HeapGraphEdge_ptr(__i)
    }
}

impl __unwrap_iter_impl_670a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut HeapObjectAllocationTracker) -> *mut *mut HeapObjectAllocationTracker {
        __to_address_HeapObjectAllocationTracker_ptr(__i)
    }
}

impl __unwrap_iter_impl_EntryInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut HeapObjectsMap_EntryInfo) -> *mut HeapObjectsMap_EntryInfo {
        __to_address_EntryInfo(__i)
    }
}

impl __unwrap_iter_impl_LargePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut LargePage) -> *mut *mut LargePage { __to_address_LargePage_ptr(__i) }
}

impl __unwrap_iter_impl_Job_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut LazyCompileDispatcher_Job) -> *mut *mut LazyCompileDispatcher_Job {
        __to_address_Job_ptr(__i)
    }
}

impl __unwrap_iter_impl_LocalUnchecked_Message_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LocalUnchecked_Message) -> *mut LocalUnchecked_Message {
        __to_address_LocalUnchecked_Message(__i)
    }
}

impl __unwrap_iter_impl_LocalUnchecked_Module_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LocalUnchecked_Module) -> *mut LocalUnchecked_Module {
        __to_address_LocalUnchecked_Module(__i)
    }
}

impl __unwrap_iter_impl_LogEventListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut LogEventListener) -> *mut *mut LogEventListener {
        __to_address_LogEventListener_ptr(__i)
    }
}

impl __unwrap_iter_impl_MachineRepresentation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MachineRepresentation) -> *mut MachineRepresentation {
        __to_address_MachineRepresentation(__i)
    }
}

impl __unwrap_iter_impl_MachineType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MachineType) -> *mut MachineType { __to_address_MachineType(__i) }
}

impl __unwrap_iter_impl_PooledVirtualMemory_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MemoryPool_PooledVirtualMemory) -> *mut MemoryPool_PooledVirtualMemory {
        __to_address_PooledVirtualMemory(__i)
    }
}

impl __unwrap_iter_impl_MutablePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut MutablePage) -> *mut *mut MutablePage { __to_address_MutablePage_ptr(__i) }
}

impl __unwrap_iter_impl_const_MutablePage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut MutablePage) -> *const *mut MutablePage {
        __to_address_const_MutablePage_ptr(__i)
    }
}

impl __unwrap_iter_impl_NormalPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut NormalPage) -> *mut *mut NormalPage {
        __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(__i)
    }
}

impl __unwrap_iter_impl_PinnedObjectEntry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PinnedObjectEntry) -> *mut PinnedObjectEntry {
        __to_address_PinnedObjectEntry(__i)
    }
}

impl __unwrap_iter_impl_PooledPage_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PooledPage) -> *mut PooledPage { __to_address_PooledPage(__i) }
}

impl __unwrap_iter_impl_ReadOnlyPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut ReadOnlyPage) -> *mut *mut ReadOnlyPage { __to_address_ReadOnlyPage_ptr(__i) }
}

impl __unwrap_iter_impl_const_ReadOnlyPage_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut ReadOnlyPage) -> *const *mut ReadOnlyPage {
        __to_address_const_ReadOnlyPage_ptr(__i)
    }
}

impl __unwrap_iter_impl_CompressedEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SafepointTableBuilder_CompressedEntry,
    ) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        __to_address_CompressedEntry_ptr(__i)
    }
}

impl __unwrap_iter_impl_8f31 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SerializeEmbedderFieldsCallback) -> *mut SerializeEmbedderFieldsCallback {
        __to_address_SerializeEmbedderFieldsCallback(__i)
    }
}

impl __unwrap_iter_impl_Tagged_Context_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Tagged_Context) -> *mut Tagged_Context { __to_address_Tagged_Context(__i) }
}

impl __unwrap_iter_impl_Tagged_HeapObject_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Tagged_HeapObject) -> *mut Tagged_HeapObject {
        __to_address_Tagged_HeapObject(__i)
    }
}

impl __unwrap_iter_impl_Tagged_NativeContext_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Tagged_NativeContext) -> *mut Tagged_NativeContext {
        __to_address_Tagged_NativeContext(__i)
    }
}

impl __unwrap_iter_impl_11c6 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut TurbofanCompilationJob) -> *mut *mut *mut TurbofanCompilationJob {
        __to_address_TurbofanCompilationJob_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_TurbofanCompilationJob_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TurbofanCompilationJob) -> *mut *mut TurbofanCompilationJob {
        __to_address_TurbofanCompilationJob_ptr(__i)
    }
}

impl __unwrap_iter_impl_Zone_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Zone) -> *mut *mut Zone { __to_address_Zone_ptr(__i) }
}

impl __unwrap_iter_impl_BasicBlock_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
    ) -> *mut *mut *mut crate::src::compiler::schedule::BasicBlock {
        __to_address_BasicBlock_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_LoopStackEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        __to_address_LoopStackEntry_ptr(__i)
    }
}

impl __unwrap_iter_impl_ExceptionHandler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        __to_address_ExceptionHandler_ptr(__i)
    }
}

impl __unwrap_iter_impl_IteratorsStates_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        __to_address_IteratorsStates_ptr(__i)
    }
}

impl __unwrap_iter_impl_CaseInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CaseInfo) -> *mut CaseInfo { __to_address_CaseInfo(__i) }
}

impl __unwrap_iter_impl_DFSStackEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut ControlEquivalence_DFSStackEntry,
    ) -> *mut *mut ControlEquivalence_DFSStackEntry {
        __to_address_DFSStackEntry_ptr(__i)
    }
}

impl __unwrap_iter_impl_DeoptimizationExit_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut DeoptimizationExit) -> *mut *mut *mut DeoptimizationExit {
        __to_address_DeoptimizationExit_ptr_ptr(__i)
    }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_5919d {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut EffectGraphReducer_NodeState) -> *mut *mut EffectGraphReducer_NodeState {
        __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_6ab33(__i)
    }
}

impl __unwrap_iter_impl_GraphDecorator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut GraphDecorator) -> *mut *mut GraphDecorator {
        __to_address_GraphDecorator_ptr(__i)
    }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_a7496 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut GraphReducer_NodeState) -> *mut *mut GraphReducer_NodeState {
        __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_26254(__i)
    }
}

impl __unwrap_iter_impl_Instruction_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Instruction) -> *mut *mut Instruction { __to_address_Instruction_ptr(__i) }
}

impl __unwrap_iter_impl_InstructionOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut InstructionOperand) -> *mut InstructionOperand {
        __to_address_InstructionOperand(__i)
    }
}

impl __unwrap_iter_impl_ScheduleGraphNode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        __to_address_ScheduleGraphNode_ptr(__i)
    }
}

impl __unwrap_iter_impl_LiveRange_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut LiveRange) -> *mut *mut LiveRange { __to_address_LiveRange_ptr(__i) }
}

impl __unwrap_iter_impl_LoopInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LoopInfo) -> *mut LoopInfo { __to_address_LoopInfo(__i) }
}

impl __unwrap_iter_impl_MoveOperands_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut MoveOperands) -> *mut *mut MoveOperands { __to_address_MoveOperands_ptr(__i) }
}

impl __unwrap_iter_impl_Node_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut Node) -> *mut *mut *mut Node { __to_address_Node_ptr_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_05ee7 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Node) -> *mut *mut Node {
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(__i)
    }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Node) -> *const *mut Node { __to_address_const_Node_ptr(__i) }
}

impl __unwrap_iter_impl_ObjectData_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut ObjectData) -> *mut *mut ObjectData { __to_address_ObjectData_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_14cbc {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut RepresentationSelector_NodeState,
    ) -> *mut *mut RepresentationSelector_NodeState {
        __Cr___to_address_NodeState_ptr_NodeState_ptr_ptr_141_1897c(__i)
    }
}

impl __unwrap_iter_impl_RpoNumber_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut RpoNumber) -> *mut *mut RpoNumber { __to_address_RpoNumber_ptr(__i) }
}

impl __unwrap_iter_impl_TopLevelLiveRange_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TopLevelLiveRange) -> *mut *mut TopLevelLiveRange {
        __to_address_TopLevelLiveRange_ptr(__i)
    }
}

impl __unwrap_iter_impl_Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Type) -> *mut Type { __Cr___to_address_Type_Type_ptr_141_ab71a(__i) }
}

impl __unwrap_iter_impl_UseInterval_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut UseInterval) -> *mut UseInterval { __to_address_UseInterval(__i) }
}

impl __unwrap_iter_impl_UsePosition_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut UsePosition) -> *mut *mut UsePosition { __to_address_UsePosition_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_Block_ptr_ptr_1_b3439 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Block) -> *mut *mut Block { __to_address_Block_ptr(__i) }
}

impl __unwrap_iter_impl_Instr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FrameStateData_Instr) -> *mut FrameStateData_Instr { __to_address_Instr(__i) }
}

impl __unwrap_iter_impl_OpIndex_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut OpIndex) -> *mut *mut OpIndex { __to_address_OpIndex_ptr(__i) }
}

impl __unwrap_iter_impl_OpIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut OpIndex) -> *mut OpIndex { __to_address_OpIndex(__i) }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_bool_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bcc5c(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_228da(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_75fc4(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5305d(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_5c9f2(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_07b33(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_8e6a_SnapshotData,
    ) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_48116(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_Type_SnapshotData,
    ) -> *mut *mut SnapshotTable_Type_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_84955(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_d119d(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut FieldValuesTable_SnapshotData) -> *mut *mut FieldValuesTable_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_bd2e4(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_ValueType_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_9d60c(__i)
    }
}

impl __unwrap_iter_impl_efda {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        __to_address_e542(__i)
    }
}

impl __unwrap_iter_impl_9e74 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        __to_address_5ab7(__i)
    }
}

impl __unwrap_iter_impl_b50c {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        __to_address_cf6c(__i)
    }
}

impl __unwrap_iter_impl_00ee {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        __to_address_fc66(__i)
    }
}

impl __unwrap_iter_impl_b4b9 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        __to_address_9222(__i)
    }
}

impl __unwrap_iter_impl_66ab {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        __to_address_0068(__i)
    }
}

impl __unwrap_iter_impl_7526 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut SnapshotTableEntry_9c35) -> *mut *mut SnapshotTableEntry_9c35 {
        __to_address_461a(__i)
    }
}

impl __unwrap_iter_impl_6961 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        __to_address_2236(__i)
    }
}

impl __unwrap_iter_impl_235f {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        __to_address_551c(__i)
    }
}

impl __unwrap_iter_impl_1a3d {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        __to_address_21e2(__i)
    }
}

impl __unwrap_iter_impl_b5c5 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        __to_address_35bd(__i)
    }
}

impl __unwrap_iter_impl_Case_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __to_address_Case(__i) }
}

impl __unwrap_iter_impl_V_Object_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut V_Object) -> *mut V_Object { __to_address_V_Object(__i) }
}

impl __unwrap_iter_impl_ShuffleWindow_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmShuffleAnalyzer_ShuffleWindow) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        __to_address_ShuffleWindow(__i)
    }
}

impl __unwrap_iter_impl_RegisterInfo_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        __to_address_RegisterInfo_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_BasicBlock_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
        __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_8f1c4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut BasicBlock) -> *const *mut BasicBlock {
        __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_2a18a(__i)
    }
}

impl __unwrap_iter_impl_ControlNode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut ControlNode) -> *mut *mut ControlNode { __to_address_ControlNode_ptr(__i) }
}

impl __unwrap_iter_impl_LoopEffects_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut LoopEffects) -> *mut *mut *mut LoopEffects {
        __to_address_LoopEffects_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_HandlerTableEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        __to_address_HandlerTableEntry_ptr(__i)
    }
}

impl __Cr___unwrap_iter_impl_Node_ptr_ptr_1_9db0b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut crate::src::maglev::maglev_ir::Node,
    ) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(__i)
    }
}

impl __unwrap_iter_impl_SpillSlotInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    ) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        __to_address_SpillSlotInfo(__i)
    }
}

impl __unwrap_iter_impl_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut SubgraphBase_3fd1_Variable) -> *mut *mut SubgraphBase_3fd1_Variable {
        __Cr___to_address_Variable_ptr_Variable_ptr_ptr_141_a2c48(__i)
    }
}

impl __unwrap_iter_impl_const_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut SubgraphBase_3fd1_Variable) -> *const *mut SubgraphBase_3fd1_Variable {
        __to_address_const_Variable_ptr(__i)
    }
}

impl __unwrap_iter_impl_ValueNode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut ValueNode) -> *mut *mut ValueNode { __to_address_ValueNode_ptr(__i) }
}

impl __unwrap_iter_impl_Capture_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Capture) -> *mut *mut Capture { __to_address_Capture_ptr(__i) }
}

impl __unwrap_iter_impl_Interval_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Interval) -> *mut Interval { __to_address_Interval(__i) }
}

impl __unwrap_iter_impl_Tree_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Tree) -> *mut *mut Tree { __to_address_Tree_ptr(__i) }
}

impl __unwrap_iter_impl_WeakScriptHandle_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WeakScriptHandle) -> *mut WeakScriptHandle { __to_address_WeakScriptHandle(__i) }
}

impl __unwrap_iter_impl_CallTarget_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CallTarget) -> *mut CallTarget { __to_address_CallTarget(__i) }
}

impl __unwrap_iter_impl_CachedDebuggingCode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DebugInfoImpl_CachedDebuggingCode) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __to_address_CachedDebuggingCode(__i)
    }
}

impl __unwrap_iter_impl_Value_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DebugSideTable_Entry_Value) -> *mut DebugSideTable_Entry_Value {
        __Cr___to_address_Value_Value_ptr_141_8056b(__i)
    }
}

impl __unwrap_iter_impl_DeserializationUnit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DeserializationUnit) -> *mut DeserializationUnit {
        __to_address_DeserializationUnit(__i)
    }
}

impl __unwrap_iter_impl_Slot_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot { __to_address_Slot(__i) }
}

impl __unwrap_iter_impl_LiftoffVarState_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LiftoffVarState) -> *mut LiftoffVarState { __to_address_LiftoffVarState(__i) }
}

impl __unwrap_iter_impl_ModuleTypeIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ModuleTypeIndex) -> *mut ModuleTypeIndex { __to_address_ModuleTypeIndex(__i) }
}

impl __unwrap_iter_impl_UnpublishedWasmCode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut UnpublishedWasmCode) -> *mut UnpublishedWasmCode {
        __to_address_UnpublishedWasmCode(__i)
    }
}

impl __unwrap_iter_impl_ValueKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ValueKind) -> *mut ValueKind { __to_address_ValueKind(__i) }
}

impl __unwrap_iter_impl_ValueType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ValueType) -> *mut ValueType { __to_address_ValueType(__i) }
}

impl __unwrap_iter_impl_WasmCode_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WasmCode) -> *mut *mut WasmCode { __to_address_WasmCode_ptr(__i) }
}

impl __unwrap_iter_impl_WasmCompilationUnit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmCompilationUnit) -> *mut WasmCompilationUnit {
        __to_address_WasmCompilationUnit(__i)
    }
}

impl __unwrap_iter_impl_WasmExport_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmExport) -> *mut WasmExport { __to_address_WasmExport(__i) }
}

impl __unwrap_iter_impl_Sampler_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Sampler) -> *mut *mut Sampler { __to_address_Sampler_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_State_ptr_ptr_1_d35b1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut State) -> *mut *mut State {
        __Cr___to_address_State_ptr_State_ptr_ptr_141_6db37(__i)
    }
}

impl __unwrap_iter_impl_String16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut String16) -> *mut String16 { __to_address_String16(__i) }
}

impl __unwrap_iter_impl_CachedScript_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut V8DebuggerAgentImpl_CachedScript,
    ) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
        __to_address_CachedScript_ptr(__i)
    }
}

impl __unwrap_iter_impl_HeapSnapshotTask_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        __to_address_HeapSnapshotTask_ptr(__i)
    }
}

impl __unwrap_iter_impl_ProfileDescriptor_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        __to_address_ProfileDescriptor(__i)
    }
}

impl __unwrap_iter_impl_fn_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __to_address_fn(__i)
    }
}

impl __unwrap_iter_impl_const_fn_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __to_address_const_fn(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_State_ptr_ptr_2f75(__i: *mut *mut Formatter_State) -> *mut *mut Formatter_State {
    __Cr___unwrap_iter_impl_State_ptr_ptr_1_30cbd::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_i8_ptr_c87f(__i: *mut i8) -> *mut i8 {
    crate::lib::__algorithm::unwrap_iter::__unwrap_iter_impl_i8_ptr_1::__Cr___unwrap_i8_ptr_cff50(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_u16_ptr_cd74(__i: *mut u16) -> *mut u16 {
    __Cr___unwrap_iter_impl_u16_ptr_1_5760b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_bool_ptr_d6a9(__i: *const bool) -> *const bool {
    __unwrap_iter_impl_const_bool_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_i8_ptr_ptr_6b33(__i: *mut *const i8) -> *mut *const i8 {
    __unwrap_iter_impl_i8_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i8_ptr_ptr_ac87(__i: *const *const i8) -> *const *const i8 {
    __unwrap_iter_impl_const_i8_ptr_ptr_1::__Cr___unwrap_i8_ptr_ptr_ff694(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_u16_ptr_46ed(__i: *const u16) -> *const u16 {
    __Cr___unwrap_iter_impl_const_u16_ptr_1_79368::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_f64_ptr_4b29(__i: *const f64) -> *const f64 {
    __unwrap_iter_impl_const_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_f32_ptr_b7ac(__i: *const f32) -> *const f32 {
    __unwrap_iter_impl_const_f32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c7f5(__i: *const UnicodeString) -> *const UnicodeString {
    __unwrap_iter_impl_const_UnicodeString_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i32_ptr_d508(__i: *const i32) -> *const i32 {
    __unwrap_iter_impl_const_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ff7d(__i: *const csub_match) -> *const csub_match {
    __unwrap_iter_impl_const_csub_match_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_75b2(__i: *const pair_i32_i32) -> *const pair_i32_i32 {
    __unwrap_iter_impl_const_pair_i32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7eb3(
    __i: *const pair_span_const_u8_span_const_u8,
) -> *const pair_span_const_u8_span_const_u8 {
    __unwrap_iter_impl_9dcf::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c47e(
    __i: *const __Cr_pair_span_const_u8_member_5423f,
) -> *const __Cr_pair_span_const_u8_member_5423f {
    __unwrap_iter_impl_65c2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8fad(
    __i: *const __Cr_pair_span_const_u8_member_1a949,
) -> *const __Cr_pair_span_const_u8_member_1a949 {
    __unwrap_iter_impl_5400::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7827(
    __i: *const __Cr_pair_span_const_u8_member_f376f,
) -> *const __Cr_pair_span_const_u8_member_f376f {
    __unwrap_iter_impl_b17b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_85a9(
    __i: *const __Cr_pair_span_const_u8_member_220ec,
) -> *const __Cr_pair_span_const_u8_member_220ec {
    __unwrap_iter_impl_279c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eac3(
    __i: *const __Cr_pair_span_const_u8_member_1bc98,
) -> *const __Cr_pair_span_const_u8_member_1bc98 {
    __unwrap_iter_impl_cafa::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_47df(
    __i: *const __Cr_pair_span_const_u8_member_022b3,
) -> *const __Cr_pair_span_const_u8_member_022b3 {
    __unwrap_iter_impl_e949::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6f95(__i: *const pair_string_string) -> *const pair_string_string {
    __unwrap_iter_impl_const_pair_string_string_ptr_1::__Cr___unwrap_pair_string_string_ptr_cf9cb(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ea61(__i: *const pair_usize_const_i8_ptr) -> *const pair_usize_const_i8_ptr {
    __unwrap_iter_impl_ae46::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4e36(
    __i: *const pair_Handle_String__Handle_Object,
) -> *const pair_Handle_String__Handle_Object {
    __unwrap_iter_impl_a213::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6b33(__i: *const __Cr_pair_fn_void_ptr_77475) -> *const __Cr_pair_fn_void_ptr_77475 {
    __unwrap_iter_impl_const_pair_fn_void_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9641(__i: *const shared_ptr_Global_Value) -> *const shared_ptr_Global_Value {
    __unwrap_iter_impl_e4d9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_48c9(__i: *const shared_ptr_StackFrame) -> *const shared_ptr_StackFrame {
    __unwrap_iter_impl_bd3a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_string_ptr_981d(__i: *const string) -> *const string {
    __unwrap_iter_impl_const_string_ptr_1::__Cr___unwrap_string_ptr_3fc35(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e7d7(__i: *const tuple_const_i8_ptr_601b) -> *const tuple_const_i8_ptr_601b {
    __unwrap_iter_impl_effb::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2770(__i: *const tuple_const_i8_ptr_0dbc) -> *const tuple_const_i8_ptr_0dbc {
    __unwrap_iter_impl_9f6b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4e20(__i: *const vector_u8) -> *const vector_u8 {
    __unwrap_iter_impl_const_vector_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1ea7(__i: *const vector_ValueType) -> *const vector_ValueType {
    __unwrap_iter_impl_const_vector_ValueType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_u8_ptr_e654(__i: *const u8) -> *const u8 {
    __unwrap_iter_impl_const_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_u32_ptr_415b(__i: *const u32) -> *const u32 {
    __unwrap_iter_impl_const_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_usize_ptr_c343(__i: *const usize) -> *const usize {
    __unwrap_iter_impl_const_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_u16_ptr_97a7(__i: *const u16) -> *const u16 {
    __Cr___unwrap_iter_impl_const_u16_ptr_1_a48b5::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ff9b(__i: *const AllocationProfile_Allocation) -> *const AllocationProfile_Allocation {
    __unwrap_iter_impl_const_Allocation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Sample_ptr_3d72(
    __i: *const AllocationProfile_Sample,
) -> *const AllocationProfile_Sample {
    __unwrap_iter_impl_const_Sample_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bd70(__i: *const CpuProfileDeoptFrame) -> *const CpuProfileDeoptFrame {
    __unwrap_iter_impl_const_CpuProfileDeoptFrame_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4542(__i: *const Isolate_UseCounterFeature) -> *const Isolate_UseCounterFeature {
    __unwrap_iter_impl_const_UseCounterFeature_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b8c2(__i: *const DiscriminatedUnion_f0d8) -> *const DiscriminatedUnion_f0d8 {
    __unwrap_iter_impl_f3b5::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_146d(__i: *const PatternItem) -> *const PatternItem {
    __unwrap_iter_impl_const_PatternItem_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0b0e(__i: *const PatternMap) -> *const PatternMap {
    __unwrap_iter_impl_const_PatternMap_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_dee6(__i: *const CodeEntryAndPosition) -> *const CodeEntryAndPosition {
    __unwrap_iter_impl_const_CodeEntryAndPosition_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c498(__i: *const CoverageBlock) -> *const CoverageBlock {
    __unwrap_iter_impl_const_CoverageBlock_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4ce6(
    __i: *const DirectHandleUnchecked_JSMessageObject,
) -> *const DirectHandleUnchecked_JSMessageObject {
    __unwrap_iter_impl_e3d9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4ec2(
    __i: *const DirectHandleUnchecked_SourceTextModule,
) -> *const DirectHandleUnchecked_SourceTextModule {
    __unwrap_iter_impl_6ea7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a0f4(__i: *const LocalUnchecked_Message) -> *const LocalUnchecked_Message {
    __unwrap_iter_impl_10d2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4d97(__i: *const LocalUnchecked_Module) -> *const LocalUnchecked_Module {
    __unwrap_iter_impl_b059::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5c45(__i: *const MachineRepresentation) -> *const MachineRepresentation {
    __unwrap_iter_impl_ecdf::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c4ad(__i: *const MachineType) -> *const MachineType {
    __unwrap_iter_impl_const_MachineType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_dfd5(__i: *const PinnedObjectEntry) -> *const PinnedObjectEntry {
    __unwrap_iter_impl_const_PinnedObjectEntry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2be0(
    __i: *const SerializeEmbedderFieldsCallback,
) -> *const SerializeEmbedderFieldsCallback {
    __unwrap_iter_impl_85cf::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9688(__i: *const SpeculationMode) -> *const SpeculationMode {
    __unwrap_iter_impl_const_SpeculationMode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8858(__i: *const Tagged_Context) -> *const Tagged_Context {
    __unwrap_iter_impl_const_Tagged_Context_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1762(__i: *const CaseInfo) -> *const CaseInfo {
    __unwrap_iter_impl_const_CaseInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3079(__i: *mut *const CompilationDependency) -> *mut *const CompilationDependency {
    __unwrap_iter_impl_CompilationDependency_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_MapRef_ptr_1a59(__i: *const MapRef) -> *const MapRef {
    __unwrap_iter_impl_const_MapRef_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Type_ptr_a605(__i: *const Type) -> *const Type {
    __unwrap_iter_impl_const_Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Block_ptr_ptr_e8aa(__i: *mut *const Block) -> *mut *const Block {
    __Cr___unwrap_iter_impl_Block_ptr_ptr_1_1654f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f0ad(__i: *const OpIndex) -> *const OpIndex {
    __unwrap_iter_impl_const_OpIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8357(__i: *const *const BasicBlock) -> *const *const BasicBlock {
    __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_23c55::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_59a7(__i: *const Interval) -> *const Interval {
    __unwrap_iter_impl_const_Interval_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0ad5(__i: *const CanonicalValueType) -> *const CanonicalValueType {
    __unwrap_iter_impl_const_CanonicalValueType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_54f7(__i: *const ModuleTypeIndex) -> *const ModuleTypeIndex {
    __unwrap_iter_impl_const_ModuleTypeIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6c5b(
    __i: *const TypeCanonicalizer_CanonicalType,
) -> *const TypeCanonicalizer_CanonicalType {
    __unwrap_iter_impl_const_CanonicalType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6c3f(__i: *const ValueKind) -> *const ValueKind {
    __unwrap_iter_impl_const_ValueKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_da30(__i: *const ValueType) -> *const ValueType {
    __unwrap_iter_impl_const_ValueType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_750e(__i: *const WasmExport) -> *const WasmExport {
    __unwrap_iter_impl_const_WasmExport_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6618(__i: *const String16) -> *const String16 {
    __unwrap_iter_impl_const_String16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_BasePage_ptr_ptr_bf0f(__i: *mut *mut BasePage) -> *mut *mut BasePage {
    __unwrap_iter_impl_BasePage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_42c4(
    __i: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __unwrap_iter_impl_3ef4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_HeapBase_ptr_ptr_6fe0(__i: *mut *mut HeapBase) -> *mut *mut HeapBase {
    __unwrap_iter_impl_HeapBase_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_927a(__i: *mut *mut MoveListener) -> *mut *mut MoveListener {
    __unwrap_iter_impl_MoveListener_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PreFinalizer_ptr_ffa8(__i: *mut PreFinalizer) -> *mut PreFinalizer {
    __unwrap_iter_impl_PreFinalizer_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cb76(
    __i: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __unwrap_iter_impl_AllocationObserver_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5e56(
    __i: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __unwrap_iter_impl_6c9a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f64_ptr_78d3(__i: *mut f64) -> *mut f64 { __unwrap_iter_impl_f64_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f32_ptr_c86e(__i: *mut f32) -> *mut f32 { __unwrap_iter_impl_f32_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_fa3b(__i: *mut UnicodeString) -> *mut UnicodeString {
    __unwrap_iter_impl_UnicodeString_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_i32_ptr_ptr_7e1d(__i: *mut *mut i32) -> *mut *mut i32 {
    __unwrap_iter_impl_i32_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_i32_ptr_75bc(__i: *mut i32) -> *mut i32 { __unwrap_iter_impl_i32_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_isize_ptr_ab0b(__i: *mut isize) -> *mut isize {
    __unwrap_iter_impl_isize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_i16_ptr_66f4(__i: *mut i16) -> *mut i16 { __unwrap_iter_impl_i16_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_i8_ptr_a6e6(__i: *mut i8) -> *mut i8 { __unwrap_iter_impl_i8_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_5a9d(__i: __bit_iterator___bitset_2_128_0) -> __bit_iterator___bitset_2_128_0 {
    __unwrap_iter_impl_4493::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bf9a(__i: __bit_iterator___bitset_2_128_1) -> __bit_iterator___bitset_2_128_1 {
    __unwrap_iter_impl_e0f8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_366b(__i: __deque_iterator_fe89) -> __deque_iterator_fe89 {
    __unwrap_iter_impl_20f3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_147e(__i: __deque_iterator_31f5) -> __deque_iterator_31f5 {
    __unwrap_iter_impl_236a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9cb3(__i: __deque_iterator_933d) -> __deque_iterator_933d {
    __unwrap_iter_impl_6acc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e763(__i: __hash_const_iterator_fc21) -> __hash_const_iterator_fc21 {
    __unwrap_iter_impl_3b08::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cb21(__i: __map_const_iterator_ce21) -> __map_const_iterator_ce21 {
    __unwrap_iter_impl_a188::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d305(__i: __map_const_iterator_2c4c) -> __map_const_iterator_2c4c {
    __unwrap_iter_impl_adc9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8e94(__i: *mut *mut __state_i8) -> *mut *mut __state_i8 {
    __unwrap_iter_impl___state_i8_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8add(__i: __tree_const_iterator_i32_50d3) -> __tree_const_iterator_i32_50d3 {
    __unwrap_iter_impl_ffd1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ac72(__i: __Cr___wrap_iter_Entry_ptr_8e023) -> *mut FastIterateArray_Entry {
    __unwrap_iter_impl___wrap_iter_Entry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4941(__i: __wrap_iter_i8_ptr) -> *mut i8 {
    __unwrap_iter_impl___wrap_iter_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_110d(__i: __wrap_iter_const_i8_ptr) -> *const i8 {
    __unwrap_iter_impl___wrap_iter_const_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_033c(__i: __wrap_iter_const_HeapObjectHeader_ptr_ptr) -> *const *const HeapObjectHeader {
    __unwrap_iter_impl_730f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f92a(__i: __wrap_iter_const_i32_ptr) -> *const i32 {
    __unwrap_iter_impl___wrap_iter_const_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_82b6(__i: __wrap_iter_6549) -> *const pair_span_const_u8_span_const_u8 {
    __unwrap_iter_impl_66a5::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bcc3(__i: __wrap_iter_const_string_ptr) -> *const string {
    __unwrap_iter_impl___wrap_iter_const_string_ptr_1::__Cr___unwrap___wrap_iter_const_string_ptr_a2fa3(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_43e6(__i: __wrap_iter_const_string_view_ptr) -> *const string_view {
    __unwrap_iter_impl_5a24::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4975(__i: __wrap_iter_const_u8_ptr) -> *const u8 {
    __unwrap_iter_impl___wrap_iter_const_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0ffa(__i: __wrap_iter_const_u32_ptr) -> *const u32 {
    __unwrap_iter_impl___wrap_iter_const_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f54a(__i: __wrap_iter_const_usize_ptr) -> *const usize {
    __unwrap_iter_impl___wrap_iter_const_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5b39(__i: __Cr___wrap_iter_const_u16_ptr_b8fd7) -> *const u16 {
    __unwrap_iter_impl___wrap_iter_const_u16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_af6d(__i: __wrap_iter_769d) -> *const DiscriminatedUnion_f0d8 {
    __unwrap_iter_impl_544d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9090(__i: __wrap_iter_e13a) -> *mut *const TemplateHashMapEntry_d008 {
    __unwrap_iter_impl_4237::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c3f3(__i: __wrap_iter_const_ExternalPointerTag_ptr) -> *const ExternalPointerTag {
    __unwrap_iter_impl_b94e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c0fb(__i: __wrap_iter_CompilationDependency_ptr_ptr) -> *mut *const CompilationDependency {
    __unwrap_iter_impl_ad8c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3b1e(__i: __Cr___wrap_iter_const_Kind_ptr_15281) -> *const Simd128BinopOp_Kind {
    __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_387a3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ea0d(__i: __Cr___wrap_iter_const_Kind_ptr_d300a) -> *const Simd128UnaryOp_Kind {
    __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_6cf22::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0f73(__i: __wrap_iter_BasePage_ptr_ptr) -> *mut *mut BasePage {
    __unwrap_iter_impl___wrap_iter_BasePage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9fc9(__i: __wrap_iter_const_BasePage_ptr_ptr) -> *const *mut BasePage {
    __unwrap_iter_impl_13aa::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_813d(__i: __wrap_iter_HeapBase_ptr_ptr) -> *mut *mut HeapBase {
    __unwrap_iter_impl___wrap_iter_HeapBase_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4c8a(__i: __wrap_iter_MoveListener_ptr_ptr) -> *mut *mut MoveListener {
    __unwrap_iter_impl_d2c1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_90f6(
    __i: __wrap_iter_AllocationObserver_ptr_ptr,
) -> *mut *mut StatsCollector_AllocationObserver {
    __unwrap_iter_impl_3981::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2ccb(__i: __wrap_iter_9cd7) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __unwrap_iter_impl_9597::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6208(__i: __wrap_iter_f64_ptr) -> *mut f64 {
    __unwrap_iter_impl___wrap_iter_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ae61(__i: __wrap_iter_f32_ptr) -> *mut f32 {
    __unwrap_iter_impl___wrap_iter_f32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1c2c(__i: __wrap_iter_i32_ptr) -> *mut i32 {
    __unwrap_iter_impl___wrap_iter_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a044(__i: __wrap_iter_14cf) -> *mut pair_const_void_ptr_const_void_ptr {
    __unwrap_iter_impl_d6b0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d28b(__i: __wrap_iter_0d59) -> *mut pair_span_const_u8_span_const_u8 {
    __unwrap_iter_impl_b910::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a0b0(__i: __wrap_iter_ed40) -> *mut pair_span_const_u8_f2cd {
    __unwrap_iter_impl_fd06::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_36df(__i: __wrap_iter_pair_usize_u32_ptr) -> *mut pair_usize_u32 {
    __unwrap_iter_impl___wrap_iter_pair_usize_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2e31(__i: __wrap_iter_pair_usize_usize_ptr) -> *mut pair_usize_usize {
    __unwrap_iter_impl_9a4e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9f93(__i: __wrap_iter_pair_usize_NormalPage_ptr_ptr) -> *mut pair_usize_NormalPage_ptr {
    __unwrap_iter_impl_a91f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d723(__i: __wrap_iter_2cb0) -> *mut pair_String16_5977 {
    __unwrap_iter_impl_8e3c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fc2c(__i: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __unwrap_iter_impl_75ce::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_440f(__i: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __unwrap_iter_impl_f5d6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7494(
    __i: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __unwrap_iter_impl_fccb::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5fb6(__i: __wrap_iter_string_ptr) -> *mut string {
    __unwrap_iter_impl___wrap_iter_string_ptr_1::__Cr___unwrap___wrap_iter_string_ptr_c1ade(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3895(__i: __wrap_iter_unique_ptr_WasmCode_ptr) -> *mut unique_ptr_WasmCode {
    __unwrap_iter_impl_80be::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8349(__i: __wrap_iter_545b) -> *mut variant_HistogramUpdate_4b84 {
    __unwrap_iter_impl_db0d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0d20(__i: __wrap_iter_u8_ptr) -> *mut u8 {
    __unwrap_iter_impl___wrap_iter_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7b97(__i: __wrap_iter_u32_ptr) -> *mut u32 {
    __unwrap_iter_impl___wrap_iter_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_06f9(__i: __wrap_iter_usize_ptr) -> *mut usize {
    __unwrap_iter_impl___wrap_iter_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4500(__i: __wrap_iter_MemoryRange_ptr) -> *mut MemoryRange {
    __unwrap_iter_impl___wrap_iter_MemoryRange_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ad1d(__i: __wrap_iter_AddressRegion_ptr) -> *mut AddressRegion {
    __unwrap_iter_impl___wrap_iter_AddressRegion_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e9e6(__i: __wrap_iter_SharedFunctionInfoAndCount_ptr) -> *mut SharedFunctionInfoAndCount {
    __unwrap_iter_impl_8214::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_afa7(__i: __Cr___wrap_iter_BreakLocation_ptr_0e1bb) -> *mut BreakLocation {
    __unwrap_iter_impl___wrap_iter_BreakLocation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1cc8(__i: __wrap_iter_BuiltinDensitySlot_ptr) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    __unwrap_iter_impl_fdff::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fb01(__i: __wrap_iter_Cluster_ptr_ptr) -> *mut *mut Cluster {
    __unwrap_iter_impl___wrap_iter_Cluster_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d1ed(__i: __wrap_iter_CoverageBlock_ptr) -> *mut CoverageBlock {
    __unwrap_iter_impl___wrap_iter_CoverageBlock_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9573(__i: __wrap_iter_dceb) -> *mut *mut HeapObjectAllocationTracker {
    __unwrap_iter_impl_6947::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0103(__i: __wrap_iter_Isolate_ptr_ptr) -> *mut *mut Isolate {
    __unwrap_iter_impl___wrap_iter_Isolate_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_90b4(__i: __wrap_iter_Job_ptr_ptr) -> *mut *mut LazyCompileDispatcher_Job {
    __unwrap_iter_impl___wrap_iter_Job_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_146b(__i: __wrap_iter_LogEventListener_ptr_ptr) -> *mut *mut LogEventListener {
    __unwrap_iter_impl_db96::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a013(__i: __wrap_iter_MutablePage_ptr_ptr) -> *mut *mut MutablePage {
    __unwrap_iter_impl_da4e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ec49(__i: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d) -> *mut *mut NormalPage {
    __unwrap_iter_impl___wrap_iter_NormalPage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7b35(__i: __wrap_iter_NumberFormatSpan_ptr) -> *mut NumberFormatSpan {
    __unwrap_iter_impl_14f0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0fb7(__i: __wrap_iter_ObjectData_ptr) -> *mut ObjectStats_ObjectData {
    __unwrap_iter_impl___wrap_iter_ObjectData_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_70d9(__i: __wrap_iter_Tagged_HeapObject_ptr) -> *mut Tagged_HeapObject {
    __unwrap_iter_impl_5ea0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7964(__i: __wrap_iter_Variable_ptr_ptr) -> *mut *mut Variable {
    __unwrap_iter_impl___wrap_iter_Variable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1d43(__i: __wrap_iter_Zone_ptr_ptr) -> *mut *mut Zone {
    __unwrap_iter_impl___wrap_iter_Zone_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_800a(__i: __wrap_iter_CaseInfo_ptr) -> *mut CaseInfo {
    __unwrap_iter_impl___wrap_iter_CaseInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c626(__i: __wrap_iter_const_ValueNode_ptr_ptr) -> *const *mut ValueNode {
    __unwrap_iter_impl_90de::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a6fb(__i: __wrap_iter_WasmCode_ptr_ptr) -> *mut *mut WasmCode {
    __unwrap_iter_impl___wrap_iter_WasmCode_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7cff(__i: __wrap_iter_WasmCompilationUnit_ptr) -> *mut WasmCompilationUnit {
    __unwrap_iter_impl_5ada::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_739e(__i: __wrap_iter_WasmExport_ptr) -> *mut WasmExport {
    __unwrap_iter_impl___wrap_iter_WasmExport_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f933(__i: __wrap_iter_Sampler_ptr_ptr) -> *mut *mut Sampler {
    __unwrap_iter_impl___wrap_iter_Sampler_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f89c(__i: __wrap_iter_String16_ptr) -> *mut String16 {
    __unwrap_iter_impl___wrap_iter_String16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2ed7(
    __i: __wrap_iter_HeapSnapshotTask_ptr_ptr,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __unwrap_iter_impl_e8d6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_483e(
    __i: __wrap_iter_fn_ptr,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __unwrap_iter_impl___wrap_iter_fn_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_624e(__i: back_insert_iterator_string) -> back_insert_iterator_string {
    __unwrap_iter_impl_back_insert_iterator_string_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ec0(
    __i: back_insert_iterator_vector_MemoryRange,
) -> back_insert_iterator_vector_MemoryRange {
    __unwrap_iter_impl_0a72::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_csub_match_ptr_d205(__i: *mut csub_match) -> *mut csub_match {
    __unwrap_iter_impl_csub_match_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a9c(
    __i: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
    __unwrap_iter_impl_66d0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_637e(__i: move_iterator_1808) -> move_iterator_1808 {
    __unwrap_iter_impl_466d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ba97(
    __i: move_iterator___wrap_iter_PooledPage_ptr,
) -> move_iterator___wrap_iter_PooledPage_ptr {
    __unwrap_iter_impl_e2ec::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0915(__i: move_iterator_9eee) -> move_iterator_9eee {
    __unwrap_iter_impl_fe8d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7939(__i: move_iterator_02cd) -> move_iterator_02cd {
    __unwrap_iter_impl_298c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6075(
    __i: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __unwrap_iter_impl_0776::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_pair_i32_i32_ptr_af68(__i: *mut pair_i32_i32) -> *mut pair_i32_i32 {
    __unwrap_iter_impl_pair_i32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0774(__i: *mut pair_i32_usize) -> *mut pair_i32_usize {
    __unwrap_iter_impl_pair_i32_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a9e0(__i: *mut pair_i32_Node_ptr) -> *mut pair_i32_Node_ptr {
    __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_32b2(__i: *mut *mut pair_i32_V8StackTraceId) -> *mut *mut pair_i32_V8StackTraceId {
    __unwrap_iter_impl_15d1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_41dc(__i: *mut pair_span_const_u8_span_const_u8) -> *mut pair_span_const_u8_span_const_u8 {
    __unwrap_iter_impl_d102::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_05b5(__i: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd {
    __unwrap_iter_impl_0fd8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b44a(
    __i: *mut __Cr_pair_span_const_u8_member_5423f,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_88561::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9c9f(
    __i: *mut __Cr_pair_span_const_u8_member_1a949,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_421bc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3eaf(
    __i: *mut __Cr_pair_span_const_u8_member_f376f,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ea184::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fc11(
    __i: *mut __Cr_pair_span_const_u8_member_220ec,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_eb7b8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_35a2(
    __i: *mut __Cr_pair_span_const_u8_member_1bc98,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_36c76::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_91af(
    __i: *mut __Cr_pair_span_const_u8_member_022b3,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ecfeb::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bf74(__i: *mut pair_string_string) -> *mut pair_string_string {
    __unwrap_iter_impl_pair_string_string_ptr_1::__Cr___unwrap_pair_string_string_ptr_1feec(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_pair_u32_u32_ptr_3ad3(__i: *mut pair_u32_u32) -> *mut pair_u32_u32 {
    __unwrap_iter_impl_pair_u32_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f5a4(__i: *mut __Cr_pair_fn_void_ptr_0232b) -> *mut __Cr_pair_fn_void_ptr_0232b {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_0d603::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ecb8(__i: *mut pair_usize_const_i8_ptr) -> *mut pair_usize_const_i8_ptr {
    __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eec3(__i: *mut *mut pair_usize_usize) -> *mut *mut pair_usize_usize {
    __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4cc4(
    __i: *mut pair_Handle_String__Handle_Object,
) -> *mut pair_Handle_String__Handle_Object {
    __unwrap_iter_impl_5f35::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_38fc(__i: *mut pair_InstanceType_MapRef) -> *mut pair_InstanceType_MapRef {
    __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5132(__i: *mut *mut pair_Tagged_String__i32) -> *mut *mut pair_Tagged_String__i32 {
    __unwrap_iter_impl_0942::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f9cb(
    __i: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __unwrap_iter_impl_1b02::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8303(__i: *mut pair_Nestability_unique_ptr_Task) -> *mut pair_Nestability_unique_ptr_Task {
    __unwrap_iter_impl_5f66::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_76ec(__i: *mut __Cr_pair_fn_void_ptr_b2c61) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_d87dc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ac75(__i: *mut *mut __Cr_pair_fn_void_ptr_77475) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __unwrap_iter_impl_pair_fn_void_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4bb7(__i: *mut __Cr_pair_fn_void_ptr_77475) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_7e3e0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0cf2(__i: reverse_iterator_542c) -> reverse_iterator_542c {
    __unwrap_iter_impl_b679::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_427f(__i: reverse_iterator_f23d) -> reverse_iterator_f23d {
    __unwrap_iter_impl_2b42::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f3c8(
    __i: reverse_iterator___wrap_iter_CaseInfo_ptr,
) -> reverse_iterator___wrap_iter_CaseInfo_ptr {
    __unwrap_iter_impl_7834::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f459(
    __i: reverse_iterator___wrap_iter_WasmExport_ptr,
) -> reverse_iterator___wrap_iter_WasmExport_ptr {
    __unwrap_iter_impl_ce7c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a850(
    __i: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> reverse_iterator_pair_i32_Node_ptr_ptr {
    __unwrap_iter_impl_5de0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_29db(__i: reverse_iterator_1bb5) -> reverse_iterator_1bb5 {
    __unwrap_iter_impl_e8ed::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b5a9(__i: reverse_iterator_ca97) -> reverse_iterator_ca97 {
    __unwrap_iter_impl_b364::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_39a7(__i: reverse_iterator_CaseInfo_ptr) -> reverse_iterator_CaseInfo_ptr {
    __unwrap_iter_impl_reverse_iterator_CaseInfo_ptr_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e659(__i: reverse_iterator_Case_ptr) -> reverse_iterator_Case_ptr {
    __unwrap_iter_impl_reverse_iterator_Case_ptr_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a5ad(__i: reverse_iterator_Tree_ptr_ptr) -> reverse_iterator_Tree_ptr_ptr {
    __unwrap_iter_impl_reverse_iterator_Tree_ptr_ptr_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ebf1(__i: reverse_iterator_WasmExport_ptr) -> reverse_iterator_WasmExport_ptr {
    __unwrap_iter_impl_d5f5::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_65f1(__i: *mut shared_ptr_Global_Value) -> *mut shared_ptr_Global_Value {
    __unwrap_iter_impl_shared_ptr_Global_Value_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_75ac(__i: *mut shared_ptr_StackFrame) -> *mut shared_ptr_StackFrame {
    __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_string_ptr_a0a5(__i: *mut string) -> *mut string {
    __unwrap_iter_impl_string_ptr_1::__Cr___unwrap_string_ptr_7e4c4(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_string_view_ptr_1136(__i: *mut string_view) -> *mut string_view {
    __unwrap_iter_impl_string_view_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c9f4(__i: *mut tuple_const_i8_ptr_601b) -> *mut tuple_const_i8_ptr_601b {
    __unwrap_iter_impl_36e8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6876(__i: *mut tuple_const_i8_ptr_0dbc) -> *mut tuple_const_i8_ptr_0dbc {
    __unwrap_iter_impl_a30f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ed7a(__i: *mut tuple_ValueNode_ptr_i32) -> *mut tuple_ValueNode_ptr_i32 {
    __unwrap_iter_impl_tuple_ValueNode_ptr_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d2c3(
    __i: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __unwrap_iter_impl_31d6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a0c(__i: *mut *mut unique_ptr_IdleTask) -> *mut *mut unique_ptr_IdleTask {
    __unwrap_iter_impl_unique_ptr_IdleTask_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d1f3(__i: *mut *mut __Cr_unique_ptr_Task_abff1) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __unwrap_iter_impl_unique_ptr_Task_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9796(__i: *mut __Cr_unique_ptr_Task_abff1) -> *mut __Cr_unique_ptr_Task_abff1 {
    __unwrap_iter_impl_unique_ptr_Task_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f9a7(__i: *mut unique_ptr_CpuProfile) -> *mut unique_ptr_CpuProfile {
    __unwrap_iter_impl_unique_ptr_CpuProfile_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cf6c(__i: *mut unique_ptr_HeapSnapshot) -> *mut unique_ptr_HeapSnapshot {
    __unwrap_iter_impl_unique_ptr_HeapSnapshot_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f2b9(
    __i: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __unwrap_iter_impl_ce33::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d0e3(__i: *mut *mut unique_ptr_DelayedEventBase) -> *mut *mut unique_ptr_DelayedEventBase {
    __unwrap_iter_impl_40df::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bb07(
    __i: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __unwrap_iter_impl_12fd::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b8ed(__i: *mut *mut unique_ptr_V8ConsoleMessage) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __unwrap_iter_impl_9e01::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4c14(__i: *mut unique_ptr_Inspectable) -> *mut unique_ptr_Inspectable {
    __unwrap_iter_impl_unique_ptr_Inspectable_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d4d9(__i: *mut variant_HistogramUpdate_4b84) -> *mut variant_HistogramUpdate_4b84 {
    __unwrap_iter_impl_4eb4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_vector_u8_ptr_be19(__i: *mut vector_u8) -> *mut vector_u8 {
    __unwrap_iter_impl_vector_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7ba2(__i: *mut *mut vector_DeserializationUnit) -> *mut *mut vector_DeserializationUnit {
    __unwrap_iter_impl_455a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2e9d(__i: *mut vector_ValueType) -> *mut vector_ValueType {
    __unwrap_iter_impl_vector_ValueType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_u8_ptr_6b9a(__i: *mut u8) -> *mut u8 { __unwrap_iter_impl_u8_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_u32_ptr_9efb(__i: *mut u32) -> *mut u32 { __unwrap_iter_impl_u32_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_usize_ptr_ptr_112e(__i: *mut *mut usize) -> *mut *mut usize {
    __unwrap_iter_impl_usize_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_u16_ptr_e878(__i: *mut u16) -> *mut u16 {
    __Cr___unwrap_iter_impl_u16_ptr_1_b7db4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Allocation_ptr_ffc3(
    __i: *mut AllocationProfile_Allocation,
) -> *mut AllocationProfile_Allocation {
    __unwrap_iter_impl_Allocation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_eb0f(
    __i: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_16c4e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Sample_ptr_ab8e(__i: *mut AllocationProfile_Sample) -> *mut AllocationProfile_Sample {
    __unwrap_iter_impl_Sample_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0376(__i: *mut CpuProfileDeoptFrame) -> *mut CpuProfileDeoptFrame {
    __unwrap_iter_impl_CpuProfileDeoptFrame_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_86de(__i: *mut Isolate_UseCounterFeature) -> *mut Isolate_UseCounterFeature {
    __unwrap_iter_impl_UseCounterFeature_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_MemoryRange_ptr_d051(__i: *mut MemoryRange) -> *mut MemoryRange {
    __unwrap_iter_impl_MemoryRange_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eeaa(__i: *mut AddressRegion) -> *mut AddressRegion {
    __unwrap_iter_impl_AddressRegion_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c1c3(__i: *mut DiscriminatedUnion_f0d8) -> *mut DiscriminatedUnion_f0d8 {
    __unwrap_iter_impl_9d50::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b3ed(__i: *mut Vector_const_u8) -> *mut Vector_const_u8 {
    __unwrap_iter_impl_Vector_const_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PatternItem_ptr_f20f(__i: *mut PatternItem) -> *mut PatternItem {
    __unwrap_iter_impl_PatternItem_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PatternMap_ptr_6959(__i: *mut PatternMap) -> *mut PatternMap {
    __unwrap_iter_impl_PatternMap_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0c4d(
    __i: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __unwrap_iter_impl_AllocationObserverCounter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_AtomicSlot_3f9d(__i: AtomicSlot) -> AtomicSlot {
    __unwrap_iter_impl_AtomicSlot_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Cluster_ptr_ptr_0ac9(__i: *mut *mut Cluster) -> *mut *mut Cluster {
    __unwrap_iter_impl_Cluster_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_06b2(__i: *mut CodeEntryAndPosition) -> *mut CodeEntryAndPosition {
    __unwrap_iter_impl_CodeEntryAndPosition_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8229(__i: *mut ContinuationRecord) -> *mut ContinuationRecord {
    __unwrap_iter_impl_ContinuationRecord_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0f5d(__i: *mut CoverageBlock) -> *mut CoverageBlock {
    __unwrap_iter_impl_CoverageBlock_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c79b(__i: *mut *mut CpuProfile_SampleInfo) -> *mut *mut CpuProfile_SampleInfo {
    __unwrap_iter_impl_SampleInfo_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f3ea(__i: *mut *mut DeoptimizationLiteral) -> *mut *mut DeoptimizationLiteral {
    __unwrap_iter_impl_DeoptimizationLiteral_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_68b3(
    __i: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    __unwrap_iter_impl_e4c3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b7e1(
    __i: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    __unwrap_iter_impl_5469::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Flag_ptr_a122(__i: *mut Flag) -> *mut Flag { __unwrap_iter_impl_Flag_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_FrameSummary_ptr_658b(__i: *mut FrameSummary) -> *mut FrameSummary {
    __unwrap_iter_impl_FrameSummary_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6d58(__i: *mut *mut GCRootsProvider) -> *mut *mut GCRootsProvider {
    __unwrap_iter_impl_GCRootsProvider_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4fe8(
    __i: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __unwrap_iter_impl_0945::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cd98(__i: *mut Handle_String_) -> *mut Handle_String_ {
    __unwrap_iter_impl_Handle_String__ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_843f(__i: *mut *mut Handle_TrustedObject) -> *mut *mut Handle_TrustedObject {
    __unwrap_iter_impl_Handle_TrustedObject_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4575(__i: *mut *mut HeapEntry) -> *mut *mut HeapEntry {
    __unwrap_iter_impl_HeapEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b1ca(__i: *mut *mut HeapGraphEdge) -> *mut *mut HeapGraphEdge {
    __unwrap_iter_impl_HeapGraphEdge_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4cb0(__i: *mut *mut HeapObjectAllocationTracker) -> *mut *mut HeapObjectAllocationTracker {
    __unwrap_iter_impl_670a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_EntryInfo_ptr_4ca0(__i: *mut HeapObjectsMap_EntryInfo) -> *mut HeapObjectsMap_EntryInfo {
    __unwrap_iter_impl_EntryInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e98c(__i: *mut *mut LargePage) -> *mut *mut LargePage {
    __unwrap_iter_impl_LargePage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Job_ptr_ptr_a65d(
    __i: *mut *mut LazyCompileDispatcher_Job,
) -> *mut *mut LazyCompileDispatcher_Job {
    __unwrap_iter_impl_Job_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e98a(__i: *mut LocalUnchecked_Message) -> *mut LocalUnchecked_Message {
    __unwrap_iter_impl_LocalUnchecked_Message_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_90d9(__i: *mut LocalUnchecked_Module) -> *mut LocalUnchecked_Module {
    __unwrap_iter_impl_LocalUnchecked_Module_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4699(__i: *mut *mut LogEventListener) -> *mut *mut LogEventListener {
    __unwrap_iter_impl_LogEventListener_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6166(__i: *mut MachineRepresentation) -> *mut MachineRepresentation {
    __unwrap_iter_impl_MachineRepresentation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_MachineType_ptr_5dda(__i: *mut MachineType) -> *mut MachineType {
    __unwrap_iter_impl_MachineType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_457d(__i: *mut MemoryPool_PooledVirtualMemory) -> *mut MemoryPool_PooledVirtualMemory {
    __unwrap_iter_impl_PooledVirtualMemory_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_39e3(__i: *mut *mut MutablePage) -> *mut *mut MutablePage {
    __unwrap_iter_impl_MutablePage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2a84(__i: *const *mut MutablePage) -> *const *mut MutablePage {
    __unwrap_iter_impl_const_MutablePage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ca67(__i: *mut *mut NormalPage) -> *mut *mut NormalPage {
    __unwrap_iter_impl_NormalPage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9eed(__i: *mut PinnedObjectEntry) -> *mut PinnedObjectEntry {
    __unwrap_iter_impl_PinnedObjectEntry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PooledPage_ptr_956f(__i: *mut PooledPage) -> *mut PooledPage {
    __unwrap_iter_impl_PooledPage_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d5ab(__i: *mut *mut ReadOnlyPage) -> *mut *mut ReadOnlyPage {
    __unwrap_iter_impl_ReadOnlyPage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_148f(__i: *const *mut ReadOnlyPage) -> *const *mut ReadOnlyPage {
    __unwrap_iter_impl_const_ReadOnlyPage_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0234(
    __i: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __unwrap_iter_impl_CompressedEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6e8f(__i: *mut SerializeEmbedderFieldsCallback) -> *mut SerializeEmbedderFieldsCallback {
    __unwrap_iter_impl_8f31::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b65f(__i: *mut Tagged_Context) -> *mut Tagged_Context {
    __unwrap_iter_impl_Tagged_Context_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7141(__i: *mut Tagged_HeapObject) -> *mut Tagged_HeapObject {
    __unwrap_iter_impl_Tagged_HeapObject_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8306(__i: *mut Tagged_NativeContext) -> *mut Tagged_NativeContext {
    __unwrap_iter_impl_Tagged_NativeContext_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f2e4(__i: *mut *mut *mut TurbofanCompilationJob) -> *mut *mut *mut TurbofanCompilationJob {
    __unwrap_iter_impl_11c6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_125a(__i: *mut *mut TurbofanCompilationJob) -> *mut *mut TurbofanCompilationJob {
    __unwrap_iter_impl_TurbofanCompilationJob_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0315(__i: UnalignedSlot_f64) -> UnalignedSlot_f64 {
    __unwrap_iter_impl_UnalignedSlot_f64_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4829(__i: UnalignedSlot_f32) -> UnalignedSlot_f32 {
    __unwrap_iter_impl_UnalignedSlot_f32_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5598(__i: UnalignedSlot_i32) -> UnalignedSlot_i32 {
    __unwrap_iter_impl_UnalignedSlot_i32_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_54cd(__i: UnalignedSlot_isize) -> UnalignedSlot_isize {
    __unwrap_iter_impl_UnalignedSlot_isize_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4e52(__i: UnalignedSlot_i16) -> UnalignedSlot_i16 {
    __unwrap_iter_impl_UnalignedSlot_i16_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_UnalignedSlot_i8_9702(__i: UnalignedSlot_i8) -> UnalignedSlot_i8 {
    __unwrap_iter_impl_UnalignedSlot_i8_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_UnalignedSlot_u8_546b(__i: UnalignedSlot_u8) -> UnalignedSlot_u8 {
    __unwrap_iter_impl_UnalignedSlot_u8_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ee6(__i: UnalignedSlot_u32) -> UnalignedSlot_u32 {
    __unwrap_iter_impl_UnalignedSlot_u32_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d619(__i: UnalignedSlot_usize) -> UnalignedSlot_usize {
    __unwrap_iter_impl_UnalignedSlot_usize_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6e1f(__i: UnalignedSlot_u16) -> UnalignedSlot_u16 {
    __unwrap_iter_impl_UnalignedSlot_u16_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Zone_ptr_ptr_3fcb(__i: *mut *mut Zone) -> *mut *mut Zone {
    __unwrap_iter_impl_Zone_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_iterator_00dc(
    __i: ZoneCompactSet_MapRef_const_iterator,
) -> ZoneCompactSet_MapRef_const_iterator {
    __unwrap_iter_impl_const_iterator_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c747(
    __i: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
) -> *mut *mut *mut crate::src::compiler::schedule::BasicBlock {
    __unwrap_iter_impl_BasicBlock_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f193(
    __i: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __unwrap_iter_impl_LoopStackEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f776(
    __i: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __unwrap_iter_impl_ExceptionHandler_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6aa8(
    __i: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __unwrap_iter_impl_IteratorsStates_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_CaseInfo_ptr_b7ad(__i: *mut CaseInfo) -> *mut CaseInfo {
    __unwrap_iter_impl_CaseInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5720(
    __i: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __unwrap_iter_impl_DFSStackEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a4e7(__i: *mut *mut *mut DeoptimizationExit) -> *mut *mut *mut DeoptimizationExit {
    __unwrap_iter_impl_DeoptimizationExit_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b33a(
    __i: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_5919d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_959c(__i: *mut *mut GraphDecorator) -> *mut *mut GraphDecorator {
    __unwrap_iter_impl_GraphDecorator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cf9e(__i: *mut *mut GraphReducer_NodeState) -> *mut *mut GraphReducer_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_a7496::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e3b7(__i: *mut *mut Instruction) -> *mut *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cdf1(__i: *mut InstructionOperand) -> *mut InstructionOperand {
    __unwrap_iter_impl_InstructionOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a005(
    __i: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __unwrap_iter_impl_ScheduleGraphNode_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7946(__i: *mut *mut LiveRange) -> *mut *mut LiveRange {
    __unwrap_iter_impl_LiveRange_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_LoopInfo_ptr_1094(__i: *mut LoopInfo) -> *mut LoopInfo {
    __unwrap_iter_impl_LoopInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bfab(__i: *mut *mut MoveOperands) -> *mut *mut MoveOperands {
    __unwrap_iter_impl_MoveOperands_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_ptr_77ad(__i: *mut *mut *mut Node) -> *mut *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_d11b(__i: *mut *mut Node) -> *mut *mut Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_05ee7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_27ee(__i: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_efe4(__i: *mut *mut ObjectData) -> *mut *mut ObjectData {
    __unwrap_iter_impl_ObjectData_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_873e(
    __i: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_14cbc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e8c5(__i: *mut *mut RpoNumber) -> *mut *mut RpoNumber {
    __unwrap_iter_impl_RpoNumber_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_12fd(__i: *mut *mut TopLevelLiveRange) -> *mut *mut TopLevelLiveRange {
    __unwrap_iter_impl_TopLevelLiveRange_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Type_ptr_739d(__i: *mut Type) -> *mut Type { __unwrap_iter_impl_Type_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_UseInterval_ptr_d58f(__i: *mut UseInterval) -> *mut UseInterval {
    __unwrap_iter_impl_UseInterval_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_aae9(__i: *mut *mut UsePosition) -> *mut *mut UsePosition {
    __unwrap_iter_impl_UsePosition_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Block_ptr_ptr_dfdc(__i: *mut *mut Block) -> *mut *mut Block {
    __Cr___unwrap_iter_impl_Block_ptr_ptr_1_b3439::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Instr_ptr_2aa2(__i: *mut FrameStateData_Instr) -> *mut FrameStateData_Instr {
    __unwrap_iter_impl_Instr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_OpIndex_ptr_ptr_7e96(__i: *mut *mut OpIndex) -> *mut *mut OpIndex {
    __unwrap_iter_impl_OpIndex_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_OpIndex_ptr_1faf(__i: *mut OpIndex) -> *mut OpIndex {
    __unwrap_iter_impl_OpIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_300e(
    __i: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4ec7(
    __i: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7a72(
    __i: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_34ba(
    __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_83f9(
    __i: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_850b(
    __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c23c(
    __i: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0cd1(
    __i: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2631(
    __i: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bcef(
    __i: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_76c6(
    __i: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_45d7(
    __i: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __unwrap_iter_impl_efda::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9dac(
    __i: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __unwrap_iter_impl_9e74::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e1bf(
    __i: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __unwrap_iter_impl_b50c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a4a4(
    __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __unwrap_iter_impl_00ee::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bc6a(
    __i: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __unwrap_iter_impl_b4b9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c075(
    __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __unwrap_iter_impl_66ab::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d129(__i: *mut *mut SnapshotTableEntry_9c35) -> *mut *mut SnapshotTableEntry_9c35 {
    __unwrap_iter_impl_7526::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_613b(
    __i: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __unwrap_iter_impl_6961::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2525(
    __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __unwrap_iter_impl_235f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3abf(
    __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __unwrap_iter_impl_1a3d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e815(
    __i: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __unwrap_iter_impl_b5c5::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Case_ptr_7676(__i: *mut SwitchOp_Case) -> *mut SwitchOp_Case {
    __unwrap_iter_impl_Case_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_V_Object_ptr_0459(__i: *mut V_Object) -> *mut V_Object {
    __unwrap_iter_impl_V_Object_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1bc1(
    __i: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __unwrap_iter_impl_ShuffleWindow_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d490(
    __i: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __unwrap_iter_impl_RegisterInfo_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4acb(__i: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
    __unwrap_iter_impl_BasicBlock_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7c5c(__i: *const *mut BasicBlock) -> *const *mut BasicBlock {
    __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_8f1c4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9c44(__i: *mut *mut ControlNode) -> *mut *mut ControlNode {
    __unwrap_iter_impl_ControlNode_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_efc1(__i: *mut *mut *mut LoopEffects) -> *mut *mut *mut LoopEffects {
    __unwrap_iter_impl_LoopEffects_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e2f9(
    __i: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __unwrap_iter_impl_HandlerTableEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_785f(
    __i: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_9db0b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1ede(
    __i: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __unwrap_iter_impl_SpillSlotInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Variable_ptr_ptr_10aa(
    __i: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    __unwrap_iter_impl_Variable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_91ff(
    __i: *const *mut SubgraphBase_3fd1_Variable,
) -> *const *mut SubgraphBase_3fd1_Variable {
    __unwrap_iter_impl_const_Variable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_84bc(__i: *mut *mut ValueNode) -> *mut *mut ValueNode {
    __unwrap_iter_impl_ValueNode_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Capture_ptr_ptr_56b3(__i: *mut *mut Capture) -> *mut *mut Capture {
    __unwrap_iter_impl_Capture_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Interval_ptr_c99d(__i: *mut Interval) -> *mut Interval {
    __unwrap_iter_impl_Interval_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Tree_ptr_ptr_9357(__i: *mut *mut Tree) -> *mut *mut Tree {
    __unwrap_iter_impl_Tree_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9b92(__i: *mut WeakScriptHandle) -> *mut WeakScriptHandle {
    __unwrap_iter_impl_WeakScriptHandle_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_CallTarget_ptr_911a(__i: *mut CallTarget) -> *mut CallTarget {
    __unwrap_iter_impl_CallTarget_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7d40(
    __i: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __unwrap_iter_impl_CachedDebuggingCode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Value_ptr_a5dc(__i: *mut DebugSideTable_Entry_Value) -> *mut DebugSideTable_Entry_Value {
    __unwrap_iter_impl_Value_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_385b(__i: *mut DeserializationUnit) -> *mut DeserializationUnit {
    __unwrap_iter_impl_DeserializationUnit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Slot_ptr_d40b(__i: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot {
    __unwrap_iter_impl_Slot_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0fde(__i: *mut LiftoffVarState) -> *mut LiftoffVarState {
    __unwrap_iter_impl_LiftoffVarState_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_712e(__i: *mut ModuleTypeIndex) -> *mut ModuleTypeIndex {
    __unwrap_iter_impl_ModuleTypeIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_947a(__i: *mut UnpublishedWasmCode) -> *mut UnpublishedWasmCode {
    __unwrap_iter_impl_UnpublishedWasmCode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ValueKind_ptr_28ac(__i: *mut ValueKind) -> *mut ValueKind {
    __unwrap_iter_impl_ValueKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ValueType_ptr_e31a(__i: *mut ValueType) -> *mut ValueType {
    __unwrap_iter_impl_ValueType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WasmCode_ptr_ptr_5870(__i: *mut *mut WasmCode) -> *mut *mut WasmCode {
    __unwrap_iter_impl_WasmCode_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8bec(__i: *mut WasmCompilationUnit) -> *mut WasmCompilationUnit {
    __unwrap_iter_impl_WasmCompilationUnit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WasmExport_ptr_a633(__i: *mut WasmExport) -> *mut WasmExport {
    __unwrap_iter_impl_WasmExport_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Sampler_ptr_ptr_ff1a(__i: *mut *mut Sampler) -> *mut *mut Sampler {
    __unwrap_iter_impl_Sampler_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_State_ptr_ptr_7886(__i: *mut *mut State) -> *mut *mut State {
    __Cr___unwrap_iter_impl_State_ptr_ptr_1_d35b1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_String16_ptr_dce5(__i: *mut String16) -> *mut String16 {
    __unwrap_iter_impl_String16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_749a(
    __i: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __unwrap_iter_impl_CachedScript_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6e44(
    __i: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __unwrap_iter_impl_HeapSnapshotTask_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1e97(
    __i: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __unwrap_iter_impl_ProfileDescriptor_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fn_ptr_7af0(
    __i: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __unwrap_iter_impl_fn_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_fn_ptr_e596(
    __i: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __unwrap_iter_impl_const_fn_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_State_ptr_ptr_9c8e(
    __orig_iter: *mut *mut Formatter_State,
    __iter: *mut *mut Formatter_State,
) -> *mut *mut Formatter_State {
    __Cr___unwrap_iter_impl_State_ptr_ptr_1_30cbd::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i8_ptr_i8_ptr_65e7(__orig_iter: *mut i8, __iter: *mut i8) -> *mut i8 {
    crate::lib::__algorithm::unwrap_iter::__unwrap_iter_impl_i8_ptr_1::__Cr___rewrap_i8_ptr_i8_ptr_d14fd(
        __orig_iter,
        __iter,
    )
}

#[inline]
pub unsafe fn __rewrap_iter_u16_ptr_u16_ptr_6fdb(__orig_iter: *mut u16, __iter: *mut u16) -> *mut u16 {
    __Cr___unwrap_iter_impl_u16_ptr_1_5760b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i8_ptr_ptr_c78d(__orig_iter: *mut *const i8, __iter: *mut *const i8) -> *mut *const i8 {
    __unwrap_iter_impl_i8_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i8_ptr_ptr_d9b2(
    __orig_iter: *const *const i8,
    __iter: *const *const i8,
) -> *const *const i8 {
    __unwrap_iter_impl_const_i8_ptr_ptr_1::__Cr___rewrap_i8_ptr_ptr_i8_ptr_ptr_082ea(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_u16_ptr_c3d0(__orig_iter: *const u16, __iter: *const u16) -> *const u16 {
    __Cr___unwrap_iter_impl_const_u16_ptr_1_79368::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_f64_ptr_8d56(__orig_iter: *const f64, __iter: *const f64) -> *const f64 {
    __unwrap_iter_impl_const_f64_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_f32_ptr_1a61(__orig_iter: *const f32, __iter: *const f32) -> *const f32 {
    __unwrap_iter_impl_const_f32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i32_ptr_cfad(__orig_iter: *const i32, __iter: *const i32) -> *const i32 {
    __unwrap_iter_impl_const_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9dd5(__orig_iter: *const csub_match, __iter: *const csub_match) -> *const csub_match {
    __unwrap_iter_impl_const_csub_match_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8cf0(__orig_iter: *const pair_i32_i32, __iter: *const pair_i32_i32) -> *const pair_i32_i32 {
    __unwrap_iter_impl_const_pair_i32_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a5a7(
    __orig_iter: *const pair_usize_const_i8_ptr,
    __iter: *const pair_usize_const_i8_ptr,
) -> *const pair_usize_const_i8_ptr {
    __unwrap_iter_impl_ae46::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_string_ptr_edd8(__orig_iter: *const string, __iter: *const string) -> *const string {
    __unwrap_iter_impl_const_string_ptr_1::__Cr___rewrap_string_ptr_string_ptr_c92ea(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1b6a(__orig_iter: *const vector_u8, __iter: *const vector_u8) -> *const vector_u8 {
    __unwrap_iter_impl_const_vector_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_u8_ptr_6cd8(__orig_iter: *const u8, __iter: *const u8) -> *const u8 {
    __unwrap_iter_impl_const_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_u32_ptr_e1e3(__orig_iter: *const u32, __iter: *const u32) -> *const u32 {
    __unwrap_iter_impl_const_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_usize_ptr_d9dc(__orig_iter: *const usize, __iter: *const usize) -> *const usize {
    __unwrap_iter_impl_const_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_u16_ptr_2679(__orig_iter: *const u16, __iter: *const u16) -> *const u16 {
    __Cr___unwrap_iter_impl_const_u16_ptr_1_a48b5::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2108(
    __orig_iter: *const AllocationProfile_Allocation,
    __iter: *const AllocationProfile_Allocation,
) -> *const AllocationProfile_Allocation {
    __unwrap_iter_impl_const_Allocation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Sample_ptr_1dbf(
    __orig_iter: *const AllocationProfile_Sample,
    __iter: *const AllocationProfile_Sample,
) -> *const AllocationProfile_Sample {
    __unwrap_iter_impl_const_Sample_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_585f(
    __orig_iter: *const CpuProfileDeoptFrame,
    __iter: *const CpuProfileDeoptFrame,
) -> *const CpuProfileDeoptFrame {
    __unwrap_iter_impl_const_CpuProfileDeoptFrame_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_275f(
    __orig_iter: *const Isolate_UseCounterFeature,
    __iter: *const Isolate_UseCounterFeature,
) -> *const Isolate_UseCounterFeature {
    __unwrap_iter_impl_const_UseCounterFeature_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1c6c(
    __orig_iter: *const DiscriminatedUnion_f0d8,
    __iter: *const DiscriminatedUnion_f0d8,
) -> *const DiscriminatedUnion_f0d8 {
    __unwrap_iter_impl_f3b5::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_af7d(
    __orig_iter: *const CodeEntryAndPosition,
    __iter: *const CodeEntryAndPosition,
) -> *const CodeEntryAndPosition {
    __unwrap_iter_impl_const_CodeEntryAndPosition_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f127(
    __orig_iter: *const CoverageBlock,
    __iter: *const CoverageBlock,
) -> *const CoverageBlock {
    __unwrap_iter_impl_const_CoverageBlock_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f0f9(
    __orig_iter: *const DirectHandleUnchecked_JSMessageObject,
    __iter: *const DirectHandleUnchecked_JSMessageObject,
) -> *const DirectHandleUnchecked_JSMessageObject {
    __unwrap_iter_impl_e3d9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_617a(
    __orig_iter: *const DirectHandleUnchecked_SourceTextModule,
    __iter: *const DirectHandleUnchecked_SourceTextModule,
) -> *const DirectHandleUnchecked_SourceTextModule {
    __unwrap_iter_impl_6ea7::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_aeb6(
    __orig_iter: *const LocalUnchecked_Message,
    __iter: *const LocalUnchecked_Message,
) -> *const LocalUnchecked_Message {
    __unwrap_iter_impl_10d2::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c62b(
    __orig_iter: *const LocalUnchecked_Module,
    __iter: *const LocalUnchecked_Module,
) -> *const LocalUnchecked_Module {
    __unwrap_iter_impl_b059::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7519(
    __orig_iter: *const MachineRepresentation,
    __iter: *const MachineRepresentation,
) -> *const MachineRepresentation {
    __unwrap_iter_impl_ecdf::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b14e(__orig_iter: *const MachineType, __iter: *const MachineType) -> *const MachineType {
    __unwrap_iter_impl_const_MachineType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_91ec(
    __orig_iter: *const PinnedObjectEntry,
    __iter: *const PinnedObjectEntry,
) -> *const PinnedObjectEntry {
    __unwrap_iter_impl_const_PinnedObjectEntry_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fb27(
    __orig_iter: *const SerializeEmbedderFieldsCallback,
    __iter: *const SerializeEmbedderFieldsCallback,
) -> *const SerializeEmbedderFieldsCallback {
    __unwrap_iter_impl_85cf::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_00bf(
    __orig_iter: *const SpeculationMode,
    __iter: *const SpeculationMode,
) -> *const SpeculationMode {
    __unwrap_iter_impl_const_SpeculationMode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_023e(
    __orig_iter: *const Tagged_Context,
    __iter: *const Tagged_Context,
) -> *const Tagged_Context {
    __unwrap_iter_impl_const_Tagged_Context_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8888(__orig_iter: *const CaseInfo, __iter: *const CaseInfo) -> *const CaseInfo {
    __unwrap_iter_impl_const_CaseInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4d1f(
    __orig_iter: *mut *const CompilationDependency,
    __iter: *mut *const CompilationDependency,
) -> *mut *const CompilationDependency {
    __unwrap_iter_impl_CompilationDependency_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_MapRef_ptr_fa12(__orig_iter: *const MapRef, __iter: *const MapRef) -> *const MapRef {
    __unwrap_iter_impl_const_MapRef_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Type_ptr_afb5(__orig_iter: *const Type, __iter: *const Type) -> *const Type {
    __unwrap_iter_impl_const_Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Block_ptr_ptr_1968(
    __orig_iter: *mut *const Block,
    __iter: *mut *const Block,
) -> *mut *const Block {
    __Cr___unwrap_iter_impl_Block_ptr_ptr_1_1654f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c627(__orig_iter: *const OpIndex, __iter: *const OpIndex) -> *const OpIndex {
    __unwrap_iter_impl_const_OpIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4f6d(
    __orig_iter: *const *const BasicBlock,
    __iter: *const *const BasicBlock,
) -> *const *const BasicBlock {
    __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_23c55::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1d28(__orig_iter: *const Interval, __iter: *const Interval) -> *const Interval {
    __unwrap_iter_impl_const_Interval_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_97b9(
    __orig_iter: *const ModuleTypeIndex,
    __iter: *const ModuleTypeIndex,
) -> *const ModuleTypeIndex {
    __unwrap_iter_impl_const_ModuleTypeIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3d29(__orig_iter: *const ValueKind, __iter: *const ValueKind) -> *const ValueKind {
    __unwrap_iter_impl_const_ValueKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_651b(__orig_iter: *const ValueType, __iter: *const ValueType) -> *const ValueType {
    __unwrap_iter_impl_const_ValueType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d371(__orig_iter: *const WasmExport, __iter: *const WasmExport) -> *const WasmExport {
    __unwrap_iter_impl_const_WasmExport_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_BasePage_ptr_ptr_ff60(
    __orig_iter: *mut *mut BasePage,
    __iter: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __unwrap_iter_impl_BasePage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_948e(
    __orig_iter: *mut BasicPersistent_MicrotaskQueue_1c92,
    __iter: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __unwrap_iter_impl_3ef4::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_HeapBase_ptr_ptr_6f74(
    __orig_iter: *mut *mut HeapBase,
    __iter: *mut *mut HeapBase,
) -> *mut *mut HeapBase {
    __unwrap_iter_impl_HeapBase_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_03cb(
    __orig_iter: *mut *mut MoveListener,
    __iter: *mut *mut MoveListener,
) -> *mut *mut MoveListener {
    __unwrap_iter_impl_MoveListener_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PreFinalizer_ptr_3ee6(
    __orig_iter: *mut PreFinalizer,
    __iter: *mut PreFinalizer,
) -> *mut PreFinalizer {
    __unwrap_iter_impl_PreFinalizer_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8743(
    __orig_iter: *mut *mut StatsCollector_AllocationObserver,
    __iter: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __unwrap_iter_impl_AllocationObserver_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8c35(
    __orig_iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __unwrap_iter_impl_6c9a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f64_ptr_f64_ptr_3aa2(__orig_iter: *mut f64, __iter: *mut f64) -> *mut f64 {
    __unwrap_iter_impl_f64_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f32_ptr_f32_ptr_a995(__orig_iter: *mut f32, __iter: *mut f32) -> *mut f32 {
    __unwrap_iter_impl_f32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c51d(__orig_iter: *mut UnicodeString, __iter: *mut UnicodeString) -> *mut UnicodeString {
    __unwrap_iter_impl_UnicodeString_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i32_ptr_ptr_27c3(__orig_iter: *mut *mut i32, __iter: *mut *mut i32) -> *mut *mut i32 {
    __unwrap_iter_impl_i32_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i32_ptr_i32_ptr_1eb3(__orig_iter: *mut i32, __iter: *mut i32) -> *mut i32 {
    __unwrap_iter_impl_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f80b(
    __orig_iter: __bit_iterator___bitset_2_128_0,
    __iter: __bit_iterator___bitset_2_128_0,
) -> __bit_iterator___bitset_2_128_0 {
    __unwrap_iter_impl_4493::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f497(
    __orig_iter: __bit_iterator___bitset_2_128_1,
    __iter: __bit_iterator___bitset_2_128_1,
) -> __bit_iterator___bitset_2_128_1 {
    __unwrap_iter_impl_e0f8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_24f8(
    __orig_iter: __deque_iterator_fe89,
    __iter: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __unwrap_iter_impl_20f3::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f603(
    __orig_iter: __deque_iterator_31f5,
    __iter: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __unwrap_iter_impl_236a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_99dd(
    __orig_iter: *mut *mut __state_i8,
    __iter: *mut *mut __state_i8,
) -> *mut *mut __state_i8 {
    __unwrap_iter_impl___state_i8_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_63df(__orig_iter: __wrap_iter_const_i8_ptr, __iter: *const i8) -> __wrap_iter_const_i8_ptr {
    __unwrap_iter_impl___wrap_iter_const_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fcc9(
    __orig_iter: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __iter: *const *const HeapObjectHeader,
) -> __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    __unwrap_iter_impl_730f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1cc6(
    __orig_iter: __wrap_iter_6549,
    __iter: *const pair_span_const_u8_span_const_u8,
) -> __wrap_iter_6549 {
    __unwrap_iter_impl_66a5::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a1d4(
    __orig_iter: __wrap_iter_const_string_ptr,
    __iter: *const string,
) -> __wrap_iter_const_string_ptr {
    __unwrap_iter_impl___wrap_iter_const_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e6d2(__orig_iter: __wrap_iter_const_u8_ptr, __iter: *const u8) -> __wrap_iter_const_u8_ptr {
    __unwrap_iter_impl___wrap_iter_const_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_da8c(
    __orig_iter: __wrap_iter_const_usize_ptr,
    __iter: *const usize,
) -> __wrap_iter_const_usize_ptr {
    __unwrap_iter_impl___wrap_iter_const_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5907(
    __orig_iter: __wrap_iter_769d,
    __iter: *const DiscriminatedUnion_f0d8,
) -> __wrap_iter_769d {
    __unwrap_iter_impl_544d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9c8d(
    __orig_iter: __wrap_iter_const_ExternalPointerTag_ptr,
    __iter: *const ExternalPointerTag,
) -> __wrap_iter_const_ExternalPointerTag_ptr {
    __unwrap_iter_impl_b94e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dbfd(
    __orig_iter: __Cr___wrap_iter_const_Kind_ptr_15281,
    __iter: *const Simd128BinopOp_Kind,
) -> __Cr___wrap_iter_const_Kind_ptr_15281 {
    __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_387a3::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_83f4(
    __orig_iter: __Cr___wrap_iter_const_Kind_ptr_d300a,
    __iter: *const Simd128UnaryOp_Kind,
) -> __Cr___wrap_iter_const_Kind_ptr_d300a {
    __Cr___unwrap_iter_impl___wrap_iter_const_Kind_ptr_1_6cf22::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4c5d(
    __orig_iter: __wrap_iter_BasePage_ptr_ptr,
    __iter: *mut *mut BasePage,
) -> __wrap_iter_BasePage_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_BasePage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5147(
    __orig_iter: __wrap_iter_const_BasePage_ptr_ptr,
    __iter: *const *mut BasePage,
) -> __wrap_iter_const_BasePage_ptr_ptr {
    __unwrap_iter_impl_13aa::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ce3e(
    __orig_iter: __wrap_iter_HeapBase_ptr_ptr,
    __iter: *mut *mut HeapBase,
) -> __wrap_iter_HeapBase_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_HeapBase_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_432a(
    __orig_iter: __wrap_iter_MoveListener_ptr_ptr,
    __iter: *mut *mut MoveListener,
) -> __wrap_iter_MoveListener_ptr_ptr {
    __unwrap_iter_impl_d2c1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_28bc(
    __orig_iter: __wrap_iter_AllocationObserver_ptr_ptr,
    __iter: *mut *mut StatsCollector_AllocationObserver,
) -> __wrap_iter_AllocationObserver_ptr_ptr {
    __unwrap_iter_impl_3981::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_293f(
    __orig_iter: __wrap_iter_9cd7,
    __iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> __wrap_iter_9cd7 {
    __unwrap_iter_impl_9597::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f84f(__orig_iter: __wrap_iter_i32_ptr, __iter: *mut i32) -> __wrap_iter_i32_ptr {
    __unwrap_iter_impl___wrap_iter_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0a74(
    __orig_iter: __wrap_iter_0d59,
    __iter: *mut pair_span_const_u8_span_const_u8,
) -> __wrap_iter_0d59 {
    __unwrap_iter_impl_b910::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0334(
    __orig_iter: __wrap_iter_ed40,
    __iter: *mut pair_span_const_u8_f2cd,
) -> __wrap_iter_ed40 {
    __unwrap_iter_impl_fd06::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1adf(__orig_iter: __wrap_iter_2cb0, __iter: *mut pair_String16_5977) -> __wrap_iter_2cb0 {
    __unwrap_iter_impl_8e3c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8364(
    __orig_iter: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
    __iter: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    __unwrap_iter_impl_75ce::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f362(
    __orig_iter: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __iter: *mut __Cr_pair_fn_void_ptr_77475,
) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    __unwrap_iter_impl_f5d6::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_49c1(
    __orig_iter: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    __iter: *mut __Cr_shared_ptr_BackingStore_908c5,
) -> __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    __unwrap_iter_impl_fccb::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ed81(__orig_iter: __wrap_iter_string_ptr, __iter: *mut string) -> __wrap_iter_string_ptr {
    __unwrap_iter_impl___wrap_iter_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5028(
    __orig_iter: __wrap_iter_545b,
    __iter: *mut variant_HistogramUpdate_4b84,
) -> __wrap_iter_545b {
    __unwrap_iter_impl_db0d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4211(__orig_iter: __wrap_iter_u8_ptr, __iter: *mut u8) -> __wrap_iter_u8_ptr {
    __unwrap_iter_impl___wrap_iter_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cebf(__orig_iter: __wrap_iter_usize_ptr, __iter: *mut usize) -> __wrap_iter_usize_ptr {
    __unwrap_iter_impl___wrap_iter_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_747b(
    __orig_iter: __wrap_iter_MemoryRange_ptr,
    __iter: *mut MemoryRange,
) -> __wrap_iter_MemoryRange_ptr {
    __unwrap_iter_impl___wrap_iter_MemoryRange_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cdfd(
    __orig_iter: __wrap_iter_AddressRegion_ptr,
    __iter: *mut AddressRegion,
) -> __wrap_iter_AddressRegion_ptr {
    __unwrap_iter_impl___wrap_iter_AddressRegion_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_02f6(
    __orig_iter: __wrap_iter_dceb,
    __iter: *mut *mut HeapObjectAllocationTracker,
) -> __wrap_iter_dceb {
    __unwrap_iter_impl_6947::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7855(
    __orig_iter: __wrap_iter_Isolate_ptr_ptr,
    __iter: *mut *mut Isolate,
) -> __wrap_iter_Isolate_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Isolate_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_af2f(
    __orig_iter: __wrap_iter_Job_ptr_ptr,
    __iter: *mut *mut LazyCompileDispatcher_Job,
) -> __wrap_iter_Job_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Job_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d8ab(
    __orig_iter: __wrap_iter_LogEventListener_ptr_ptr,
    __iter: *mut *mut LogEventListener,
) -> __wrap_iter_LogEventListener_ptr_ptr {
    __unwrap_iter_impl_db96::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3a06(
    __orig_iter: __wrap_iter_MutablePage_ptr_ptr,
    __iter: *mut *mut MutablePage,
) -> __wrap_iter_MutablePage_ptr_ptr {
    __unwrap_iter_impl_da4e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_065c(
    __orig_iter: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
    __iter: *mut *mut NormalPage,
) -> __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    __unwrap_iter_impl___wrap_iter_NormalPage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3561(
    __orig_iter: __wrap_iter_Tagged_HeapObject_ptr,
    __iter: *mut Tagged_HeapObject,
) -> __wrap_iter_Tagged_HeapObject_ptr {
    __unwrap_iter_impl_5ea0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3614(
    __orig_iter: __wrap_iter_Zone_ptr_ptr,
    __iter: *mut *mut Zone,
) -> __wrap_iter_Zone_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Zone_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_909e(
    __orig_iter: __wrap_iter_CaseInfo_ptr,
    __iter: *mut CaseInfo,
) -> __wrap_iter_CaseInfo_ptr {
    __unwrap_iter_impl___wrap_iter_CaseInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6b1f(
    __orig_iter: __wrap_iter_WasmCompilationUnit_ptr,
    __iter: *mut WasmCompilationUnit,
) -> __wrap_iter_WasmCompilationUnit_ptr {
    __unwrap_iter_impl_5ada::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_efb3(
    __orig_iter: __wrap_iter_WasmExport_ptr,
    __iter: *mut WasmExport,
) -> __wrap_iter_WasmExport_ptr {
    __unwrap_iter_impl___wrap_iter_WasmExport_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e057(
    __orig_iter: __wrap_iter_Sampler_ptr_ptr,
    __iter: *mut *mut Sampler,
) -> __wrap_iter_Sampler_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Sampler_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3f5b(
    __orig_iter: __wrap_iter_String16_ptr,
    __iter: *mut String16,
) -> __wrap_iter_String16_ptr {
    __unwrap_iter_impl___wrap_iter_String16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_375f(
    __orig_iter: __wrap_iter_HeapSnapshotTask_ptr_ptr,
    __iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> __wrap_iter_HeapSnapshotTask_ptr_ptr {
    __unwrap_iter_impl_e8d6::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3251(
    __orig_iter: __wrap_iter_fn_ptr,
    __iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> __wrap_iter_fn_ptr {
    __unwrap_iter_impl___wrap_iter_fn_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_668b(
    __orig_iter: back_insert_iterator_string,
    __iter: back_insert_iterator_string,
) -> back_insert_iterator_string {
    __unwrap_iter_impl_back_insert_iterator_string_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0862(
    __orig_iter: back_insert_iterator_vector_MemoryRange,
    __iter: back_insert_iterator_vector_MemoryRange,
) -> back_insert_iterator_vector_MemoryRange {
    __unwrap_iter_impl_0a72::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_csub_match_ptr_395d(
    __orig_iter: *mut csub_match,
    __iter: *mut csub_match,
) -> *mut csub_match {
    __unwrap_iter_impl_csub_match_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b815(
    __orig_iter: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __iter: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
    __unwrap_iter_impl_66d0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9c23(__orig_iter: move_iterator_1808, __iter: move_iterator_1808) -> move_iterator_1808 {
    __unwrap_iter_impl_466d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1365(
    __orig_iter: move_iterator___wrap_iter_PooledPage_ptr,
    __iter: move_iterator___wrap_iter_PooledPage_ptr,
) -> move_iterator___wrap_iter_PooledPage_ptr {
    __unwrap_iter_impl_e2ec::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9b13(__orig_iter: move_iterator_9eee, __iter: move_iterator_9eee) -> move_iterator_9eee {
    __unwrap_iter_impl_fe8d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7b7f(__orig_iter: move_iterator_02cd, __iter: move_iterator_02cd) -> move_iterator_02cd {
    __unwrap_iter_impl_298c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b0f7(
    __orig_iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __unwrap_iter_impl_0776::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_pair_i32_i32_ptr_41ac(
    __orig_iter: *mut pair_i32_i32,
    __iter: *mut pair_i32_i32,
) -> *mut pair_i32_i32 {
    __unwrap_iter_impl_pair_i32_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4088(__orig_iter: *mut pair_i32_usize, __iter: *mut pair_i32_usize) -> *mut pair_i32_usize {
    __unwrap_iter_impl_pair_i32_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4865(
    __orig_iter: *mut pair_i32_Node_ptr,
    __iter: *mut pair_i32_Node_ptr,
) -> *mut pair_i32_Node_ptr {
    __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6c09(
    __orig_iter: *mut *mut pair_i32_V8StackTraceId,
    __iter: *mut *mut pair_i32_V8StackTraceId,
) -> *mut *mut pair_i32_V8StackTraceId {
    __unwrap_iter_impl_15d1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7cb4(
    __orig_iter: *mut pair_span_const_u8_span_const_u8,
    __iter: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __unwrap_iter_impl_d102::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_db20(
    __orig_iter: *mut pair_span_const_u8_f2cd,
    __iter: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __unwrap_iter_impl_0fd8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c20a(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_5423f,
    __iter: *mut __Cr_pair_span_const_u8_member_5423f,
) -> *mut __Cr_pair_span_const_u8_member_5423f {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_88561::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_597c(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_1a949,
    __iter: *mut __Cr_pair_span_const_u8_member_1a949,
) -> *mut __Cr_pair_span_const_u8_member_1a949 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_421bc::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ee44(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_f376f,
    __iter: *mut __Cr_pair_span_const_u8_member_f376f,
) -> *mut __Cr_pair_span_const_u8_member_f376f {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ea184::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9811(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_220ec,
    __iter: *mut __Cr_pair_span_const_u8_member_220ec,
) -> *mut __Cr_pair_span_const_u8_member_220ec {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_eb7b8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a6dc(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_1bc98,
    __iter: *mut __Cr_pair_span_const_u8_member_1bc98,
) -> *mut __Cr_pair_span_const_u8_member_1bc98 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_36c76::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_36e6(
    __orig_iter: *mut __Cr_pair_span_const_u8_member_022b3,
    __iter: *mut __Cr_pair_span_const_u8_member_022b3,
) -> *mut __Cr_pair_span_const_u8_member_022b3 {
    __Cr___unwrap_iter_impl_pair_span_const_u8_member_ptr_1_ecfeb::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_00cf(
    __orig_iter: *mut pair_string_string,
    __iter: *mut pair_string_string,
) -> *mut pair_string_string {
    __unwrap_iter_impl_pair_string_string_ptr_1::__Cr___rewrap_pair_string_string_ptr_pair_string_string_ptr_914ea(
        __orig_iter,
        __iter,
    )
}

#[inline]
pub unsafe fn __rewrap_iter_pair_u32_u32_ptr_61b1(
    __orig_iter: *mut pair_u32_u32,
    __iter: *mut pair_u32_u32,
) -> *mut pair_u32_u32 {
    __unwrap_iter_impl_pair_u32_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6dfd(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_0232b,
    __iter: *mut __Cr_pair_fn_void_ptr_0232b,
) -> *mut __Cr_pair_fn_void_ptr_0232b {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_0d603::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_82e1(
    __orig_iter: *mut pair_usize_const_i8_ptr,
    __iter: *mut pair_usize_const_i8_ptr,
) -> *mut pair_usize_const_i8_ptr {
    __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_725c(
    __orig_iter: *mut *mut pair_usize_usize,
    __iter: *mut *mut pair_usize_usize,
) -> *mut *mut pair_usize_usize {
    __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fea0(
    __orig_iter: *mut pair_Handle_String__Handle_Object,
    __iter: *mut pair_Handle_String__Handle_Object,
) -> *mut pair_Handle_String__Handle_Object {
    __unwrap_iter_impl_5f35::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cf5e(
    __orig_iter: *mut pair_InstanceType_MapRef,
    __iter: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7828(
    __orig_iter: *mut *mut pair_Tagged_String__i32,
    __iter: *mut *mut pair_Tagged_String__i32,
) -> *mut *mut pair_Tagged_String__i32 {
    __unwrap_iter_impl_0942::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9f54(
    __orig_iter: *mut *mut pair_Nestability_unique_ptr_Task,
    __iter: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __unwrap_iter_impl_1b02::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_659f(
    __orig_iter: *mut pair_Nestability_unique_ptr_Task,
    __iter: *mut pair_Nestability_unique_ptr_Task,
) -> *mut pair_Nestability_unique_ptr_Task {
    __unwrap_iter_impl_5f66::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_efac(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_b2c61,
    __iter: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_d87dc::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2481(
    __orig_iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __unwrap_iter_impl_pair_fn_void_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2f0e(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_77475,
    __iter: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __Cr___unwrap_iter_impl_pair_fn_void_ptr_ptr_1_7e3e0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5dee(
    __orig_iter: reverse_iterator_542c,
    __iter: reverse_iterator_542c,
) -> reverse_iterator_542c {
    __unwrap_iter_impl_b679::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1829(
    __orig_iter: reverse_iterator_f23d,
    __iter: reverse_iterator_f23d,
) -> reverse_iterator_f23d {
    __unwrap_iter_impl_2b42::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_86dd(
    __orig_iter: reverse_iterator___wrap_iter_CaseInfo_ptr,
    __iter: reverse_iterator___wrap_iter_CaseInfo_ptr,
) -> reverse_iterator___wrap_iter_CaseInfo_ptr {
    __unwrap_iter_impl_7834::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1e9b(
    __orig_iter: reverse_iterator___wrap_iter_WasmExport_ptr,
    __iter: reverse_iterator___wrap_iter_WasmExport_ptr,
) -> reverse_iterator___wrap_iter_WasmExport_ptr {
    __unwrap_iter_impl_ce7c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3e94(
    __orig_iter: reverse_iterator_pair_i32_Node_ptr_ptr,
    __iter: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> reverse_iterator_pair_i32_Node_ptr_ptr {
    __unwrap_iter_impl_5de0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7dd9(
    __orig_iter: reverse_iterator_1bb5,
    __iter: reverse_iterator_1bb5,
) -> reverse_iterator_1bb5 {
    __unwrap_iter_impl_e8ed::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_411c(
    __orig_iter: reverse_iterator_ca97,
    __iter: reverse_iterator_ca97,
) -> reverse_iterator_ca97 {
    __unwrap_iter_impl_b364::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ed9c(
    __orig_iter: reverse_iterator_CaseInfo_ptr,
    __iter: reverse_iterator_CaseInfo_ptr,
) -> reverse_iterator_CaseInfo_ptr {
    __unwrap_iter_impl_reverse_iterator_CaseInfo_ptr_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_51fc(
    __orig_iter: reverse_iterator_Case_ptr,
    __iter: reverse_iterator_Case_ptr,
) -> reverse_iterator_Case_ptr {
    __unwrap_iter_impl_reverse_iterator_Case_ptr_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3981(
    __orig_iter: reverse_iterator_Tree_ptr_ptr,
    __iter: reverse_iterator_Tree_ptr_ptr,
) -> reverse_iterator_Tree_ptr_ptr {
    __unwrap_iter_impl_reverse_iterator_Tree_ptr_ptr_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7261(
    __orig_iter: reverse_iterator_WasmExport_ptr,
    __iter: reverse_iterator_WasmExport_ptr,
) -> reverse_iterator_WasmExport_ptr {
    __unwrap_iter_impl_d5f5::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9ee9(
    __orig_iter: *mut shared_ptr_Global_Value,
    __iter: *mut shared_ptr_Global_Value,
) -> *mut shared_ptr_Global_Value {
    __unwrap_iter_impl_shared_ptr_Global_Value_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_357a(
    __orig_iter: *mut shared_ptr_StackFrame,
    __iter: *mut shared_ptr_StackFrame,
) -> *mut shared_ptr_StackFrame {
    __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_string_ptr_6f15(__orig_iter: *mut string, __iter: *mut string) -> *mut string {
    __unwrap_iter_impl_string_ptr_1::__Cr___rewrap_string_ptr_string_ptr_45fe3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_string_view_ptr_4283(
    __orig_iter: *mut string_view,
    __iter: *mut string_view,
) -> *mut string_view {
    __unwrap_iter_impl_string_view_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3f2a(
    __orig_iter: *mut tuple_const_i8_ptr_601b,
    __iter: *mut tuple_const_i8_ptr_601b,
) -> *mut tuple_const_i8_ptr_601b {
    __unwrap_iter_impl_36e8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3815(
    __orig_iter: *mut tuple_const_i8_ptr_0dbc,
    __iter: *mut tuple_const_i8_ptr_0dbc,
) -> *mut tuple_const_i8_ptr_0dbc {
    __unwrap_iter_impl_a30f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_34a7(
    __orig_iter: *mut tuple_ValueNode_ptr_i32,
    __iter: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    __unwrap_iter_impl_tuple_ValueNode_ptr_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e30a(
    __orig_iter: *mut unique_ptr_array_PersistentNode_256,
    __iter: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __unwrap_iter_impl_31d6::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3bee(
    __orig_iter: *mut *mut unique_ptr_IdleTask,
    __iter: *mut *mut unique_ptr_IdleTask,
) -> *mut *mut unique_ptr_IdleTask {
    __unwrap_iter_impl_unique_ptr_IdleTask_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_49b1(
    __orig_iter: *mut *mut __Cr_unique_ptr_Task_abff1,
    __iter: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __unwrap_iter_impl_unique_ptr_Task_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d11b(
    __orig_iter: *mut __Cr_unique_ptr_Task_abff1,
    __iter: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    __unwrap_iter_impl_unique_ptr_Task_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_981f(
    __orig_iter: *mut unique_ptr_CpuProfile,
    __iter: *mut unique_ptr_CpuProfile,
) -> *mut unique_ptr_CpuProfile {
    __unwrap_iter_impl_unique_ptr_CpuProfile_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e653(
    __orig_iter: *mut unique_ptr_HeapSnapshot,
    __iter: *mut unique_ptr_HeapSnapshot,
) -> *mut unique_ptr_HeapSnapshot {
    __unwrap_iter_impl_unique_ptr_HeapSnapshot_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0f82(
    __orig_iter: *mut *mut unique_ptr_TurbofanCompilationJob,
    __iter: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __unwrap_iter_impl_ce33::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2b69(
    __orig_iter: *mut *mut unique_ptr_DelayedEventBase,
    __iter: *mut *mut unique_ptr_DelayedEventBase,
) -> *mut *mut unique_ptr_DelayedEventBase {
    __unwrap_iter_impl_40df::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_296f(
    __orig_iter: *mut unique_ptr_CompilationEventCallback,
    __iter: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __unwrap_iter_impl_12fd::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e5bd(
    __orig_iter: *mut *mut unique_ptr_V8ConsoleMessage,
    __iter: *mut *mut unique_ptr_V8ConsoleMessage,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __unwrap_iter_impl_9e01::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bc31(
    __orig_iter: *mut unique_ptr_Inspectable,
    __iter: *mut unique_ptr_Inspectable,
) -> *mut unique_ptr_Inspectable {
    __unwrap_iter_impl_unique_ptr_Inspectable_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_31ce(
    __orig_iter: *mut variant_HistogramUpdate_4b84,
    __iter: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    __unwrap_iter_impl_4eb4::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_vector_u8_ptr_7515(__orig_iter: *mut vector_u8, __iter: *mut vector_u8) -> *mut vector_u8 {
    __unwrap_iter_impl_vector_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_524d(
    __orig_iter: *mut *mut vector_DeserializationUnit,
    __iter: *mut *mut vector_DeserializationUnit,
) -> *mut *mut vector_DeserializationUnit {
    __unwrap_iter_impl_455a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7088(
    __orig_iter: *mut vector_ValueType,
    __iter: *mut vector_ValueType,
) -> *mut vector_ValueType {
    __unwrap_iter_impl_vector_ValueType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_u8_ptr_u8_ptr_62e3(__orig_iter: *mut u8, __iter: *mut u8) -> *mut u8 {
    __unwrap_iter_impl_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_u32_ptr_u32_ptr_7e41(__orig_iter: *mut u32, __iter: *mut u32) -> *mut u32 {
    __unwrap_iter_impl_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_usize_ptr_ptr_fdbd(
    __orig_iter: *mut *mut usize,
    __iter: *mut *mut usize,
) -> *mut *mut usize {
    __unwrap_iter_impl_usize_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_u16_ptr_u16_ptr_246f(__orig_iter: *mut u16, __iter: *mut u16) -> *mut u16 {
    __Cr___unwrap_iter_impl_u16_ptr_1_b7db4::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Allocation_ptr_f656(
    __orig_iter: *mut AllocationProfile_Allocation,
    __iter: *mut AllocationProfile_Allocation,
) -> *mut AllocationProfile_Allocation {
    __unwrap_iter_impl_Allocation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_d37e(
    __orig_iter: *mut *mut AllocationProfile_Node,
    __iter: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_16c4e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Sample_ptr_450b(
    __orig_iter: *mut AllocationProfile_Sample,
    __iter: *mut AllocationProfile_Sample,
) -> *mut AllocationProfile_Sample {
    __unwrap_iter_impl_Sample_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6f99(
    __orig_iter: *mut CpuProfileDeoptFrame,
    __iter: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    __unwrap_iter_impl_CpuProfileDeoptFrame_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d1c4(
    __orig_iter: *mut Isolate_UseCounterFeature,
    __iter: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    __unwrap_iter_impl_UseCounterFeature_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_MemoryRange_ptr_12e0(
    __orig_iter: *mut MemoryRange,
    __iter: *mut MemoryRange,
) -> *mut MemoryRange {
    __unwrap_iter_impl_MemoryRange_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e2ae(__orig_iter: *mut AddressRegion, __iter: *mut AddressRegion) -> *mut AddressRegion {
    __unwrap_iter_impl_AddressRegion_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8baa(
    __orig_iter: *mut DiscriminatedUnion_f0d8,
    __iter: *mut DiscriminatedUnion_f0d8,
) -> *mut DiscriminatedUnion_f0d8 {
    __unwrap_iter_impl_9d50::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8c05(
    __orig_iter: *mut Vector_const_u8,
    __iter: *mut Vector_const_u8,
) -> *mut Vector_const_u8 {
    __unwrap_iter_impl_Vector_const_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PatternItem_ptr_0582(
    __orig_iter: *mut PatternItem,
    __iter: *mut PatternItem,
) -> *mut PatternItem {
    __unwrap_iter_impl_PatternItem_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PatternMap_ptr_57e7(
    __orig_iter: *mut PatternMap,
    __iter: *mut PatternMap,
) -> *mut PatternMap {
    __unwrap_iter_impl_PatternMap_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4537(
    __orig_iter: *mut AllocationCounter_AllocationObserverCounter,
    __iter: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __unwrap_iter_impl_AllocationObserverCounter_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Cluster_ptr_ptr_5ab2(
    __orig_iter: *mut *mut Cluster,
    __iter: *mut *mut Cluster,
) -> *mut *mut Cluster {
    __unwrap_iter_impl_Cluster_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_15bf(
    __orig_iter: *mut CodeEntryAndPosition,
    __iter: *mut CodeEntryAndPosition,
) -> *mut CodeEntryAndPosition {
    __unwrap_iter_impl_CodeEntryAndPosition_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2e39(
    __orig_iter: *mut ContinuationRecord,
    __iter: *mut ContinuationRecord,
) -> *mut ContinuationRecord {
    __unwrap_iter_impl_ContinuationRecord_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9ede(__orig_iter: *mut CoverageBlock, __iter: *mut CoverageBlock) -> *mut CoverageBlock {
    __unwrap_iter_impl_CoverageBlock_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a303(
    __orig_iter: *mut *mut CpuProfile_SampleInfo,
    __iter: *mut *mut CpuProfile_SampleInfo,
) -> *mut *mut CpuProfile_SampleInfo {
    __unwrap_iter_impl_SampleInfo_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fa5d(
    __orig_iter: *mut *mut DeoptimizationLiteral,
    __iter: *mut *mut DeoptimizationLiteral,
) -> *mut *mut DeoptimizationLiteral {
    __unwrap_iter_impl_DeoptimizationLiteral_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_94b7(
    __orig_iter: *mut DirectHandleUnchecked_JSMessageObject,
    __iter: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    __unwrap_iter_impl_e4c3::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ff96(
    __orig_iter: *mut DirectHandleUnchecked_SourceTextModule,
    __iter: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    __unwrap_iter_impl_5469::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Flag_ptr_dea8(__orig_iter: *mut Flag, __iter: *mut Flag) -> *mut Flag {
    __unwrap_iter_impl_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FrameSummary_ptr_568d(
    __orig_iter: *mut FrameSummary,
    __iter: *mut FrameSummary,
) -> *mut FrameSummary {
    __unwrap_iter_impl_FrameSummary_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9b9f(
    __orig_iter: *mut *mut GCRootsProvider,
    __iter: *mut *mut GCRootsProvider,
) -> *mut *mut GCRootsProvider {
    __unwrap_iter_impl_GCRootsProvider_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b6fe(
    __orig_iter: *mut *mut Handle_InState_SourceTextModule_5_6,
    __iter: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __unwrap_iter_impl_0945::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a43f(
    __orig_iter: *mut *mut Handle_TrustedObject,
    __iter: *mut *mut Handle_TrustedObject,
) -> *mut *mut Handle_TrustedObject {
    __unwrap_iter_impl_Handle_TrustedObject_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f94b(__orig_iter: *mut *mut HeapEntry, __iter: *mut *mut HeapEntry) -> *mut *mut HeapEntry {
    __unwrap_iter_impl_HeapEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4443(
    __orig_iter: *mut *mut HeapGraphEdge,
    __iter: *mut *mut HeapGraphEdge,
) -> *mut *mut HeapGraphEdge {
    __unwrap_iter_impl_HeapGraphEdge_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_15cd(
    __orig_iter: *mut *mut HeapObjectAllocationTracker,
    __iter: *mut *mut HeapObjectAllocationTracker,
) -> *mut *mut HeapObjectAllocationTracker {
    __unwrap_iter_impl_670a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_EntryInfo_ptr_1048(
    __orig_iter: *mut HeapObjectsMap_EntryInfo,
    __iter: *mut HeapObjectsMap_EntryInfo,
) -> *mut HeapObjectsMap_EntryInfo {
    __unwrap_iter_impl_EntryInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2ba5(__orig_iter: *mut *mut LargePage, __iter: *mut *mut LargePage) -> *mut *mut LargePage {
    __unwrap_iter_impl_LargePage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Job_ptr_ptr_20ee(
    __orig_iter: *mut *mut LazyCompileDispatcher_Job,
    __iter: *mut *mut LazyCompileDispatcher_Job,
) -> *mut *mut LazyCompileDispatcher_Job {
    __unwrap_iter_impl_Job_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9d3a(
    __orig_iter: *mut LocalUnchecked_Message,
    __iter: *mut LocalUnchecked_Message,
) -> *mut LocalUnchecked_Message {
    __unwrap_iter_impl_LocalUnchecked_Message_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f5a9(
    __orig_iter: *mut LocalUnchecked_Module,
    __iter: *mut LocalUnchecked_Module,
) -> *mut LocalUnchecked_Module {
    __unwrap_iter_impl_LocalUnchecked_Module_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_930f(
    __orig_iter: *mut *mut LogEventListener,
    __iter: *mut *mut LogEventListener,
) -> *mut *mut LogEventListener {
    __unwrap_iter_impl_LogEventListener_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5a8f(
    __orig_iter: *mut MachineRepresentation,
    __iter: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    __unwrap_iter_impl_MachineRepresentation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_MachineType_ptr_e2f1(
    __orig_iter: *mut MachineType,
    __iter: *mut MachineType,
) -> *mut MachineType {
    __unwrap_iter_impl_MachineType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2632(
    __orig_iter: *mut MemoryPool_PooledVirtualMemory,
    __iter: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __unwrap_iter_impl_PooledVirtualMemory_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3e35(
    __orig_iter: *mut *mut MutablePage,
    __iter: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    __unwrap_iter_impl_MutablePage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fd42(
    __orig_iter: *const *mut MutablePage,
    __iter: *const *mut MutablePage,
) -> *const *mut MutablePage {
    __unwrap_iter_impl_const_MutablePage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_513c(
    __orig_iter: *mut *mut NormalPage,
    __iter: *mut *mut NormalPage,
) -> *mut *mut NormalPage {
    __unwrap_iter_impl_NormalPage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_062a(
    __orig_iter: *mut PinnedObjectEntry,
    __iter: *mut PinnedObjectEntry,
) -> *mut PinnedObjectEntry {
    __unwrap_iter_impl_PinnedObjectEntry_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PooledPage_ptr_348b(
    __orig_iter: *mut PooledPage,
    __iter: *mut PooledPage,
) -> *mut PooledPage {
    __unwrap_iter_impl_PooledPage_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2ce4(
    __orig_iter: *mut *mut ReadOnlyPage,
    __iter: *mut *mut ReadOnlyPage,
) -> *mut *mut ReadOnlyPage {
    __unwrap_iter_impl_ReadOnlyPage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_41c0(
    __orig_iter: *const *mut ReadOnlyPage,
    __iter: *const *mut ReadOnlyPage,
) -> *const *mut ReadOnlyPage {
    __unwrap_iter_impl_const_ReadOnlyPage_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7c9c(
    __orig_iter: *mut *mut SafepointTableBuilder_CompressedEntry,
    __iter: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __unwrap_iter_impl_CompressedEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_623d(
    __orig_iter: *mut SerializeEmbedderFieldsCallback,
    __iter: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializeEmbedderFieldsCallback {
    __unwrap_iter_impl_8f31::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bd01(__orig_iter: *mut Tagged_Context, __iter: *mut Tagged_Context) -> *mut Tagged_Context {
    __unwrap_iter_impl_Tagged_Context_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9337(
    __orig_iter: *mut Tagged_HeapObject,
    __iter: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    __unwrap_iter_impl_Tagged_HeapObject_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bf80(
    __orig_iter: *mut Tagged_NativeContext,
    __iter: *mut Tagged_NativeContext,
) -> *mut Tagged_NativeContext {
    __unwrap_iter_impl_Tagged_NativeContext_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_41a9(
    __orig_iter: *mut *mut *mut TurbofanCompilationJob,
    __iter: *mut *mut *mut TurbofanCompilationJob,
) -> *mut *mut *mut TurbofanCompilationJob {
    __unwrap_iter_impl_11c6::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9f7d(
    __orig_iter: *mut *mut TurbofanCompilationJob,
    __iter: *mut *mut TurbofanCompilationJob,
) -> *mut *mut TurbofanCompilationJob {
    __unwrap_iter_impl_TurbofanCompilationJob_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Zone_ptr_ptr_3871(__orig_iter: *mut *mut Zone, __iter: *mut *mut Zone) -> *mut *mut Zone {
    __unwrap_iter_impl_Zone_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_iterator_9cdc(
    __orig_iter: ZoneCompactSet_MapRef_const_iterator,
    __iter: ZoneCompactSet_MapRef_const_iterator,
) -> ZoneCompactSet_MapRef_const_iterator {
    __unwrap_iter_impl_const_iterator_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_287b(
    __orig_iter: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
    __iter: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
) -> *mut *mut *mut crate::src::compiler::schedule::BasicBlock {
    __unwrap_iter_impl_BasicBlock_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7e21(
    __orig_iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __unwrap_iter_impl_LoopStackEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_553e(
    __orig_iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __unwrap_iter_impl_ExceptionHandler_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9632(
    __orig_iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __unwrap_iter_impl_IteratorsStates_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_CaseInfo_ptr_dc80(__orig_iter: *mut CaseInfo, __iter: *mut CaseInfo) -> *mut CaseInfo {
    __unwrap_iter_impl_CaseInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b5bd(
    __orig_iter: *mut *mut ControlEquivalence_DFSStackEntry,
    __iter: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __unwrap_iter_impl_DFSStackEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5880(
    __orig_iter: *mut *mut *mut DeoptimizationExit,
    __iter: *mut *mut *mut DeoptimizationExit,
) -> *mut *mut *mut DeoptimizationExit {
    __unwrap_iter_impl_DeoptimizationExit_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7bc7(
    __orig_iter: *mut *mut EffectGraphReducer_NodeState,
    __iter: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_5919d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f541(
    __orig_iter: *mut *mut GraphDecorator,
    __iter: *mut *mut GraphDecorator,
) -> *mut *mut GraphDecorator {
    __unwrap_iter_impl_GraphDecorator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6011(
    __orig_iter: *mut *mut GraphReducer_NodeState,
    __iter: *mut *mut GraphReducer_NodeState,
) -> *mut *mut GraphReducer_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_a7496::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6a04(
    __orig_iter: *mut *mut Instruction,
    __iter: *mut *mut Instruction,
) -> *mut *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_243f(
    __orig_iter: *mut InstructionOperand,
    __iter: *mut InstructionOperand,
) -> *mut InstructionOperand {
    __unwrap_iter_impl_InstructionOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c90d(
    __orig_iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __unwrap_iter_impl_ScheduleGraphNode_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e81c(
    __orig_iter: *mut *mut MoveOperands,
    __iter: *mut *mut MoveOperands,
) -> *mut *mut MoveOperands {
    __unwrap_iter_impl_MoveOperands_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_ptr_c13e(
    __orig_iter: *mut *mut *mut Node,
    __iter: *mut *mut *mut Node,
) -> *mut *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_c16f(__orig_iter: *mut *mut Node, __iter: *mut *mut Node) -> *mut *mut Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_05ee7::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_361e(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3eed(
    __orig_iter: *mut *mut ObjectData,
    __iter: *mut *mut ObjectData,
) -> *mut *mut ObjectData {
    __unwrap_iter_impl_ObjectData_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_eb87(
    __orig_iter: *mut *mut RepresentationSelector_NodeState,
    __iter: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __Cr___unwrap_iter_impl_NodeState_ptr_ptr_1_14cbc::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_efeb(__orig_iter: *mut *mut RpoNumber, __iter: *mut *mut RpoNumber) -> *mut *mut RpoNumber {
    __unwrap_iter_impl_RpoNumber_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6402(
    __orig_iter: *mut *mut TopLevelLiveRange,
    __iter: *mut *mut TopLevelLiveRange,
) -> *mut *mut TopLevelLiveRange {
    __unwrap_iter_impl_TopLevelLiveRange_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Type_ptr_3316(__orig_iter: *mut Type, __iter: *mut Type) -> *mut Type {
    __unwrap_iter_impl_Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_UseInterval_ptr_a10d(
    __orig_iter: *mut UseInterval,
    __iter: *mut UseInterval,
) -> *mut UseInterval {
    __unwrap_iter_impl_UseInterval_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3bf9(
    __orig_iter: *mut *mut UsePosition,
    __iter: *mut *mut UsePosition,
) -> *mut *mut UsePosition {
    __unwrap_iter_impl_UsePosition_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Block_ptr_ptr_28c8(
    __orig_iter: *mut *mut Block,
    __iter: *mut *mut Block,
) -> *mut *mut Block {
    __Cr___unwrap_iter_impl_Block_ptr_ptr_1_b3439::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_OpIndex_ptr_ptr_9b78(
    __orig_iter: *mut *mut OpIndex,
    __iter: *mut *mut OpIndex,
) -> *mut *mut OpIndex {
    __unwrap_iter_impl_OpIndex_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_OpIndex_ptr_e674(__orig_iter: *mut OpIndex, __iter: *mut OpIndex) -> *mut OpIndex {
    __unwrap_iter_impl_OpIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a179(
    __orig_iter: *mut *mut SnapshotTable_bool_SnapshotData,
    __iter: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2286(
    __orig_iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5f6d(
    __orig_iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2f38(
    __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cda1(
    __orig_iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_33c2(
    __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d2c3(
    __orig_iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0b03(
    __orig_iter: *mut *mut SnapshotTable_Type_SnapshotData,
    __iter: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c38b(
    __orig_iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_353b(
    __orig_iter: *mut *mut FieldValuesTable_SnapshotData,
    __iter: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e951(
    __orig_iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dd83(
    __orig_iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __unwrap_iter_impl_efda::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1728(
    __orig_iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __unwrap_iter_impl_9e74::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_556e(
    __orig_iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __unwrap_iter_impl_b50c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c14b(
    __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __unwrap_iter_impl_00ee::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3513(
    __orig_iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __unwrap_iter_impl_b4b9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_180c(
    __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __unwrap_iter_impl_66ab::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_368d(
    __orig_iter: *mut *mut SnapshotTableEntry_9c35,
    __iter: *mut *mut SnapshotTableEntry_9c35,
) -> *mut *mut SnapshotTableEntry_9c35 {
    __unwrap_iter_impl_7526::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_be94(
    __orig_iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __unwrap_iter_impl_6961::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b711(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __unwrap_iter_impl_235f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6fa4(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __unwrap_iter_impl_1a3d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_065f(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __unwrap_iter_impl_b5c5::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Case_ptr_68b1(
    __orig_iter: *mut SwitchOp_Case,
    __iter: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    __unwrap_iter_impl_Case_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_V_Object_ptr_63d8(__orig_iter: *mut V_Object, __iter: *mut V_Object) -> *mut V_Object {
    __unwrap_iter_impl_V_Object_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_94c3(
    __orig_iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __unwrap_iter_impl_ShuffleWindow_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_af99(
    __orig_iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __unwrap_iter_impl_RegisterInfo_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_db7b(
    __orig_iter: *mut *mut BasicBlock,
    __iter: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    __unwrap_iter_impl_BasicBlock_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c5ec(
    __orig_iter: *const *mut BasicBlock,
    __iter: *const *mut BasicBlock,
) -> *const *mut BasicBlock {
    __Cr___unwrap_iter_impl_const_BasicBlock_ptr_ptr_1_8f1c4::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2b9f(
    __orig_iter: *mut *mut *mut LoopEffects,
    __iter: *mut *mut *mut LoopEffects,
) -> *mut *mut *mut LoopEffects {
    __unwrap_iter_impl_LoopEffects_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d6b2(
    __orig_iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __unwrap_iter_impl_HandlerTableEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_8471(
    __orig_iter: *mut *mut crate::src::maglev::maglev_ir::Node,
    __iter: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __Cr___unwrap_iter_impl_Node_ptr_ptr_1_9db0b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9431(
    __orig_iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __unwrap_iter_impl_SpillSlotInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Variable_ptr_ptr_8bc4(
    __orig_iter: *mut *mut SubgraphBase_3fd1_Variable,
    __iter: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    __unwrap_iter_impl_Variable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f3c3(
    __orig_iter: *const *mut SubgraphBase_3fd1_Variable,
    __iter: *const *mut SubgraphBase_3fd1_Variable,
) -> *const *mut SubgraphBase_3fd1_Variable {
    __unwrap_iter_impl_const_Variable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_666b(__orig_iter: *mut *mut ValueNode, __iter: *mut *mut ValueNode) -> *mut *mut ValueNode {
    __unwrap_iter_impl_ValueNode_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Interval_ptr_6c2e(__orig_iter: *mut Interval, __iter: *mut Interval) -> *mut Interval {
    __unwrap_iter_impl_Interval_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Tree_ptr_ptr_d128(__orig_iter: *mut *mut Tree, __iter: *mut *mut Tree) -> *mut *mut Tree {
    __unwrap_iter_impl_Tree_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_84ea(
    __orig_iter: *mut WeakScriptHandle,
    __iter: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __unwrap_iter_impl_WeakScriptHandle_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_CallTarget_ptr_ea7b(
    __orig_iter: *mut CallTarget,
    __iter: *mut CallTarget,
) -> *mut CallTarget {
    __unwrap_iter_impl_CallTarget_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0275(
    __orig_iter: *mut DebugInfoImpl_CachedDebuggingCode,
    __iter: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __unwrap_iter_impl_CachedDebuggingCode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Value_ptr_1acc(
    __orig_iter: *mut DebugSideTable_Entry_Value,
    __iter: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __unwrap_iter_impl_Value_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_31b1(
    __orig_iter: *mut DeserializationUnit,
    __iter: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    __unwrap_iter_impl_DeserializationUnit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3a27(
    __orig_iter: *mut LiftoffVarState,
    __iter: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    __unwrap_iter_impl_LiftoffVarState_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d376(
    __orig_iter: *mut ModuleTypeIndex,
    __iter: *mut ModuleTypeIndex,
) -> *mut ModuleTypeIndex {
    __unwrap_iter_impl_ModuleTypeIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d445(
    __orig_iter: *mut UnpublishedWasmCode,
    __iter: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    __unwrap_iter_impl_UnpublishedWasmCode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ValueKind_ptr_1a60(__orig_iter: *mut ValueKind, __iter: *mut ValueKind) -> *mut ValueKind {
    __unwrap_iter_impl_ValueKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ValueType_ptr_fa87(__orig_iter: *mut ValueType, __iter: *mut ValueType) -> *mut ValueType {
    __unwrap_iter_impl_ValueType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WasmCode_ptr_ptr_4c24(
    __orig_iter: *mut *mut WasmCode,
    __iter: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    __unwrap_iter_impl_WasmCode_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_53ee(
    __orig_iter: *mut WasmCompilationUnit,
    __iter: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __unwrap_iter_impl_WasmCompilationUnit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WasmExport_ptr_fc23(
    __orig_iter: *mut WasmExport,
    __iter: *mut WasmExport,
) -> *mut WasmExport {
    __unwrap_iter_impl_WasmExport_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Sampler_ptr_ptr_cc28(
    __orig_iter: *mut *mut Sampler,
    __iter: *mut *mut Sampler,
) -> *mut *mut Sampler {
    __unwrap_iter_impl_Sampler_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_State_ptr_ptr_01ca(
    __orig_iter: *mut *mut State,
    __iter: *mut *mut State,
) -> *mut *mut State {
    __Cr___unwrap_iter_impl_State_ptr_ptr_1_d35b1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_String16_ptr_9081(__orig_iter: *mut String16, __iter: *mut String16) -> *mut String16 {
    __unwrap_iter_impl_String16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7bc2(
    __orig_iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __unwrap_iter_impl_CachedScript_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c0e9(
    __orig_iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __unwrap_iter_impl_HeapSnapshotTask_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_88f5(
    __orig_iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __unwrap_iter_impl_ProfileDescriptor_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fn_ptr_fn_ptr_252e(
    __orig_iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __iter: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __unwrap_iter_impl_fn_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_fn_ptr_3a3d(
    __orig_iter: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __iter: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __unwrap_iter_impl_const_fn_ptr_1::__rewrap(__orig_iter, __iter)
}
