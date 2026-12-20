// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__bit_reference::__bit_iterator___bitset_2_128_0;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::insert_iterator::insert_iterator_set_HeapObjectHeader_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__memory::shared_ptr::shared_ptr_StackFrame;
use crate::lib::__utility::pair::{pair_i32_i32, pair_usize_usize};
use crate::lib::regex::{__state_i8, csub_match};
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, UseInterval, UsePosition,
};
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, Simd128ShuffleOp, SwitchOp_Case};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_Snapshot, FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35,
    SnapshotTableEntry_MapMaskAndOr_NoKeyData, SnapshotTableEntry_OpIndex_VariableData,
    SnapshotTableEntry_Type_NoKeyData, SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_ObjectField, SnapshotTableEntry_ValueType_NoKeyData,
    SnapshotTableEntry_bool_NoKeyData, SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    SnapshotTable_8e6a_SnapshotData, SnapshotTable_MapMaskAndOr_SnapshotData,
    SnapshotTable_OpIndex_VariableData_SnapshotData, SnapshotTable_Type_SnapshotData,
    SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_Snapshot, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleAnalyzer_ShuffleWindow,
};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_IntVector, back_insert_iterator_bf2d, back_insert_iterator_vector_MemoryRange,
    back_insert_iterator_vector_NormalPage_ptr,
};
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
    __Cr___wrap_iter_const_Value_ptr_961c9, __Cr___wrap_iter_const_Value_ptr_f3f47, __wrap_iter_0d59, __wrap_iter_545b,
    __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr,
    __wrap_iter_CaseInfo_ptr, __wrap_iter_MemoryRange_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_const_OpIndex_ptr,
    __wrap_iter_const_ValueType_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_ed40, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile,
    unique_ptr_DelayedEventBase, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_6c4e;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef,
    pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32, pair_ValueNode_ptr_Field,
    pair_const_PendingAssessment_ptr_i32, pair_const_PhiOp_ptr_const_OpIndex, pair_i32_Node_ptr,
    pair_i32_V8StackTraceId, pair_i32_usize, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
    pair_usize_const_i8_ptr,
};
use crate::src::copies::lib::__vector::vector::{vector_DeserializationUnit, vector_u8};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::debug::debug_coverage::CoverageBlock;
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedValue};
use crate::src::execution::frames::FrameSummary;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSAny, DirectHandleUnchecked_JSGeneratorObject, DirectHandleUnchecked_JSMessageObject,
    DirectHandleUnchecked_Map, DirectHandleUnchecked_Object, DirectHandleUnchecked_SourceTextModule,
    DirectHandleUnchecked_String_, Handle_InState_SourceTextModule_5_6, Handle_Map, Handle_Object,
    Handle_TrustedObject,
};
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweepingOnMutatorThreadObserver;
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::ParallelItem;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::heap::spaces::PageIterator;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_parser::JsonProperty;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{ControlNode, InlinedAllocation, ValueNode};
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdge;
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_Map, Tagged_NativeContext, Tagged_String_};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
use crate::src::parsing::parser::Parser_ExportClauseData;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo};
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, CpuProfile_SampleInfo};
use crate::src::regexp::regexp_ast::{CharacterRange, Interval, Tree};
use crate::src::runtime::runtime_regexp::CompiledReplacement_ReplacementPart;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::sort_builtins::Cluster;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::{WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle};
use crate::src::wasm::wasm_module::{CallTarget, WasmExport};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_out_result_988e {
    pub in_: *const MaglevLoopPeeler_ExitEdge,
    pub out: back_insert_iterator_IntVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1449 {
    pub __in_: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __out_: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2954 {
    pub __in_: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub __out_: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_874e {
    pub __in_: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    pub __out_: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ScriptData_ptr_ScriptData_ptr {
    pub __in_: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    pub __out_: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    pub __in_: *mut *mut Formatter_State,
    pub __out_: *mut *mut Formatter_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bool_ptr_bool_ptr {
    pub __in_: *mut bool,
    pub __out_: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_i8_ptr_i8_ptr {
    pub __in_: *mut i8,
    pub __out_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u16_ptr_u16_ptr {
    pub __in_: *mut u16,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_88eb {
    pub __in_: *const i8,
    pub __out_: back_insert_iterator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
    pub __in_: *const *const i8,
    pub __out_: *mut *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
    pub __in_: *const u16,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_f64_ptr_f64_ptr {
    pub __in_: *const f64,
    pub __out_: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_f32_ptr_f32_ptr {
    pub __in_: *const f32,
    pub __out_: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i32_ptr_i32_ptr {
    pub __in_: *const i32,
    pub __out_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6390 {
    pub __in_: *const csub_match,
    pub __out_: *mut csub_match,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d2dd {
    pub __in_: *const pair_i32_i32,
    pub __out_: *mut pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d6b9 {
    pub __in_: *const pair_span_const_u8_span_const_u8,
    pub __out_: *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2b4f {
    pub __in_: *const pair_usize_const_i8_ptr,
    pub __out_: *mut pair_usize_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5cf0 {
    pub __in_: *const pair_InstanceType_MapRef,
    pub __out_: *mut pair_InstanceType_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_67ed {
    pub __in_: *const vector_u8,
    pub __out_: *mut vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    pub __in_: *const u8,
    pub __out_: __wrap_iter_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u8_ptr_u8_ptr {
    pub __in_: *const u8,
    pub __out_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u8_ptr_u16_ptr {
    pub __in_: *const u8,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u32_ptr_u32_ptr {
    pub __in_: *const u32,
    pub __out_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_usize_ptr_usize_ptr {
    pub __in_: *const usize,
    pub __out_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u16_ptr_u8_ptr {
    pub __in_: *const u16,
    pub __out_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    pub __in_: *const u16,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_929c {
    pub __in_: *const AllocationProfile_Allocation,
    pub __out_: *mut AllocationProfile_Allocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Sample_ptr_Sample_ptr {
    pub __in_: *const AllocationProfile_Sample,
    pub __out_: *mut AllocationProfile_Sample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_46bb {
    pub __in_: *const CpuProfileDeoptFrame,
    pub __out_: *mut CpuProfileDeoptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fcc5 {
    pub __in_: *const Isolate_UseCounterFeature,
    pub __out_: *mut Isolate_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_58a2 {
    pub __in_: *const AddressRegion,
    pub __out_: *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7cd5 {
    pub __in_: *const DiscriminatedUnion_f0d8,
    pub __out_: *mut DiscriminatedUnion_f0d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8b59 {
    pub __in_: *const CodeEntryAndPosition,
    pub __out_: *mut CodeEntryAndPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e004 {
    pub __in_: *const CoverageBlock,
    pub __out_: *mut CoverageBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cc7f {
    pub __in_: *const DirectHandleUnchecked_JSMessageObject,
    pub __out_: *mut DirectHandleUnchecked_JSMessageObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_76ca {
    pub __in_: *const DirectHandleUnchecked_SourceTextModule,
    pub __out_: *mut DirectHandleUnchecked_SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dfde {
    pub __in_: *const LocalUnchecked_Message,
    pub __out_: *mut LocalUnchecked_Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9387 {
    pub __in_: *const LocalUnchecked_Module,
    pub __out_: *mut LocalUnchecked_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bc5e {
    pub __in_: *const MachineRepresentation,
    pub __out_: *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8b7a {
    pub __in_: *const MachineType,
    pub __out_: *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4858 {
    pub __in_: *const PinnedObjectEntry,
    pub __out_: *mut PinnedObjectEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_96db {
    pub __in_: *const SerializeEmbedderFieldsCallback,
    pub __out_: *mut SerializeEmbedderFieldsCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2899 {
    pub __in_: *const Tagged_Context,
    pub __out_: *mut Tagged_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b0c8 {
    pub __in_: *const Tagged_String_,
    pub __out_: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
    pub __in_: *const CaseInfo,
    pub __out_: *mut CaseInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_MapRef_ptr_MapRef_ptr {
    pub __in_: *const MapRef,
    pub __out_: *mut MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Type_ptr_Type_ptr {
    pub __in_: *const Type,
    pub __out_: *mut Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    pub __in_: *mut *const Block,
    pub __out_: *mut *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1551 {
    pub __in_: *mut *const FrameStateOp,
    pub __out_: *mut *const FrameStateOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6852 {
    pub __in_: *const MemoryRepresentation,
    pub __out_: *mut MemoryRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_OpIndex_ptr_OpIndex_ptr {
    pub __in_: *const OpIndex,
    pub __out_: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4b61 {
    pub __in_: *mut *const Operation,
    pub __out_: *mut *const Operation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ac8b {
    pub __in_: *mut *const Simd128ShuffleOp,
    pub __out_: *mut *const Simd128ShuffleOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b1dc {
    pub __in_: *mut *const BasicBlock,
    pub __out_: *mut *const BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Interval_ptr_Interval_ptr {
    pub __in_: *const Interval,
    pub __out_: *mut Interval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f29c {
    pub __in_: *const ModuleTypeIndex,
    pub __out_: *mut ModuleTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_899c {
    pub __in_: *const ValueKind,
    pub __out_: *mut ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3610 {
    pub __in_: *const ValueType,
    pub __out_: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_09f4 {
    pub __in_: *const WasmExport,
    pub __out_: *mut WasmExport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_BasePage_ptr_ptr_b9d9 {
    pub __in_: *mut *mut BasePage,
    pub __out_: *mut *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_85a9 {
    pub __in_: *mut BasicPersistent_MicrotaskQueue_1c92,
    pub __out_: *mut BasicPersistent_MicrotaskQueue_1c92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_HeapBase_ptr_ptr_096a {
    pub __in_: *mut *mut HeapBase,
    pub __out_: *mut *mut HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_be2c {
    pub __in_: *mut *mut MoveListener,
    pub __out_: *mut *mut MoveListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_PreFinalizer_ptr_92f9 {
    pub __in_: *mut PreFinalizer,
    pub __out_: *mut PreFinalizer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e9ea {
    pub __in_: *mut *mut StatsCollector_AllocationObserver,
    pub __out_: *mut *mut StatsCollector_AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ebd2 {
    pub __in_: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    pub __out_: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f64_ptr_f64_ptr {
    pub __in_: *mut f64,
    pub __out_: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f32_ptr_f32_ptr {
    pub __in_: *mut f32,
    pub __out_: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    pub __in_: *mut *mut i32,
    pub __out_: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_i32_ptr_i32_ptr {
    pub __in_: *mut i32,
    pub __out_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2832 {
    pub __in_: __bit_iterator___bitset_2_128_0,
    pub __out_: __bit_iterator___bitset_2_128_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cb83 {
    pub __in_: __deque_iterator_fe89,
    pub __out_: __deque_iterator_fe89,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7f9c {
    pub __in_: __deque_iterator_31f5,
    pub __out_: __deque_iterator_31f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c4be {
    pub __in_: *mut *mut __state_i8,
    pub __out_: *mut *mut __state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c19d {
    pub __in_: __tree_const_iterator_6c4e,
    pub __out_: insert_iterator_set_HeapObjectHeader_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f4e4 {
    pub __in_: __wrap_iter_const_i8_ptr,
    pub __out_: back_insert_iterator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_47f6 {
    pub __in_: __wrap_iter_6549,
    pub __out_: *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4368 {
    pub __in_: __wrap_iter_const_u8_ptr,
    pub __out_: __wrap_iter_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_const_u8_ptr_u8_ptr {
    pub __in_: __wrap_iter_const_u8_ptr,
    pub __out_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4952 {
    pub __in_: __wrap_iter_769d,
    pub __out_: *mut DiscriminatedUnion_f0d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f9e1 {
    pub __in_: __wrap_iter_const_OpIndex_ptr,
    pub __out_: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1cf1 {
    pub __in_: __Cr___wrap_iter_const_Value_ptr_f3f47,
    pub __out_: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c0f1 {
    pub __in_: __Cr___wrap_iter_const_Value_ptr_961c9,
    pub __out_: *mut ConstantExpressionInterface_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_48d7 {
    pub __in_: __wrap_iter_const_ValueType_ptr,
    pub __out_: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a516 {
    pub __in_: __wrap_iter_BasePage_ptr_ptr,
    pub __out_: *mut *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_96be {
    pub __in_: __wrap_iter_545b,
    pub __out_: *mut variant_HistogramUpdate_4b84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a6b9 {
    pub __in_: __wrap_iter_u8_ptr,
    pub __out_: __wrap_iter_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_u8_ptr_u8_ptr {
    pub __in_: __wrap_iter_u8_ptr,
    pub __out_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_84d3 {
    pub __in_: __wrap_iter_MemoryRange_ptr,
    pub __out_: back_insert_iterator_vector_MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4111 {
    pub __in_: __wrap_iter_AddressRegion_ptr,
    pub __out_: *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9906 {
    pub __in_: __wrap_iter_Tagged_HeapObject_ptr,
    pub __out_: *mut Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c35e {
    pub __in_: __wrap_iter_CaseInfo_ptr,
    pub __out_: __wrap_iter_CaseInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f256 {
    pub __in_: __wrap_iter_WasmCompilationUnit_ptr,
    pub __out_: *mut WasmCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5596 {
    pub __in_: __wrap_iter_WasmExport_ptr,
    pub __out_: __wrap_iter_WasmExport_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d2f4 {
    pub __in_: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    pub __out_: *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9e08 {
    pub __in_: move_iterator_1808,
    pub __out_: *mut MemoryPool_PooledVirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0927 {
    pub __in_: move_iterator___wrap_iter_PooledPage_ptr,
    pub __out_: *mut PooledPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4490 {
    pub __in_: move_iterator_9eee,
    pub __out_: *mut DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0aba {
    pub __in_: move_iterator_02cd,
    pub __out_: *mut UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_16f0 {
    pub __in_: *mut *mut pair_const_PendingAssessment_ptr_i32,
    pub __out_: *mut *mut pair_const_PendingAssessment_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5388 {
    pub __in_: *mut pair_const_PhiOp_ptr_const_OpIndex,
    pub __out_: *mut pair_const_PhiOp_ptr_const_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_96a3 {
    pub __in_: *mut pair_i32_usize,
    pub __out_: *mut pair_i32_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2730 {
    pub __in_: *mut pair_i32_Node_ptr,
    pub __out_: *mut pair_i32_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d8d4 {
    pub __in_: *mut *mut pair_i32_V8StackTraceId,
    pub __out_: *mut *mut pair_i32_V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_059a {
    pub __in_: *mut pair_span_const_u8_span_const_u8,
    pub __out_: __wrap_iter_0d59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_87c7 {
    pub __in_: *mut pair_span_const_u8_span_const_u8,
    pub __out_: *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0abd {
    pub __in_: *mut pair_span_const_u8_f2cd,
    pub __out_: __wrap_iter_ed40,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0387 {
    pub __in_: *mut pair_span_const_u8_f2cd,
    pub __out_: *mut pair_span_const_u8_f2cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b60e {
    pub __in_: *mut __Cr_pair_fn_void_ptr_0232b,
    pub __out_: *mut __Cr_pair_fn_void_ptr_0232b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_947e {
    pub __in_: *mut *mut pair_usize_usize,
    pub __out_: *mut *mut pair_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e21d {
    pub __in_: *mut pair_InstanceType_MapRef,
    pub __out_: *mut pair_InstanceType_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e60d {
    pub __in_: *mut *mut pair_Tagged_String__i32,
    pub __out_: *mut *mut pair_Tagged_String__i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c02b {
    pub __in_: *mut pair_ValueNode_ptr_Field,
    pub __out_: *mut pair_ValueNode_ptr_Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_80c2 {
    pub __in_: *mut *mut pair_Nestability_unique_ptr_Task,
    pub __out_: *mut *mut pair_Nestability_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8d70 {
    pub __in_: *mut pair_Nestability_unique_ptr_Task,
    pub __out_: __deque_iterator_fe89,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6aa4 {
    pub __in_: *mut pair_Nestability_unique_ptr_Task,
    pub __out_: *mut pair_Nestability_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3c26 {
    pub __in_: *mut __Cr_pair_fn_void_ptr_b2c61,
    pub __out_: *mut __Cr_pair_fn_void_ptr_b2c61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_82af {
    pub __in_: *mut *mut __Cr_pair_fn_void_ptr_77475,
    pub __out_: *mut *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5414 {
    pub __in_: *mut __Cr_pair_fn_void_ptr_77475,
    pub __out_: *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cb6d {
    pub __in_: reverse_iterator_pair_i32_Node_ptr_ptr,
    pub __out_: reverse_iterator_pair_i32_Node_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_02b8 {
    pub __in_: reverse_iterator_1bb5,
    pub __out_: reverse_iterator_542c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_08ad {
    pub __in_: reverse_iterator_ca97,
    pub __out_: reverse_iterator_f23d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bf79 {
    pub __in_: reverse_iterator_CaseInfo_ptr,
    pub __out_: reverse_iterator___wrap_iter_CaseInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9038 {
    pub __in_: reverse_iterator_Case_ptr,
    pub __out_: reverse_iterator_Case_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5f1b {
    pub __in_: reverse_iterator_Tree_ptr_ptr,
    pub __out_: reverse_iterator_Tree_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_84bb {
    pub __in_: reverse_iterator_WasmExport_ptr,
    pub __out_: reverse_iterator___wrap_iter_WasmExport_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bb94 {
    pub __in_: *mut shared_ptr_StackFrame,
    pub __out_: *mut shared_ptr_StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cb32 {
    pub __in_: *mut tuple_ValueNode_ptr_i32,
    pub __out_: *mut tuple_ValueNode_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dea6 {
    pub __in_: *mut unique_ptr_array_PersistentNode_256,
    pub __out_: *mut unique_ptr_array_PersistentNode_256,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_99ce {
    pub __in_: *mut *mut unique_ptr_IdleTask,
    pub __out_: *mut *mut unique_ptr_IdleTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_001b {
    pub __in_: *mut *mut __Cr_unique_ptr_Task_abff1,
    pub __out_: *mut *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d72d {
    pub __in_: *mut __Cr_unique_ptr_Task_abff1,
    pub __out_: *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_267c {
    pub __in_: *mut unique_ptr_CpuProfile,
    pub __out_: *mut unique_ptr_CpuProfile,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0737 {
    pub __in_: *mut unique_ptr_HeapSnapshot,
    pub __out_: *mut unique_ptr_HeapSnapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_67e9 {
    pub __in_: *mut *mut unique_ptr_TurbofanCompilationJob,
    pub __out_: *mut *mut unique_ptr_TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ef91 {
    pub __in_: *mut *mut unique_ptr_DelayedEventBase,
    pub __out_: *mut *mut unique_ptr_DelayedEventBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f299 {
    pub __in_: *mut unique_ptr_CompilationEventCallback,
    pub __out_: *mut unique_ptr_CompilationEventCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_06da {
    pub __in_: *mut *mut unique_ptr_V8ConsoleMessage,
    pub __out_: *mut *mut unique_ptr_V8ConsoleMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_25de {
    pub __in_: *mut unique_ptr_Inspectable,
    pub __out_: *mut unique_ptr_Inspectable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_644b {
    pub __in_: *mut variant_HistogramUpdate_4b84,
    pub __out_: *mut variant_HistogramUpdate_4b84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f9b0 {
    pub __in_: *mut *mut vector_DeserializationUnit,
    pub __out_: *mut *mut vector_DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u8_ptr_u8_ptr {
    pub __in_: *mut u8,
    pub __out_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u32_ptr_u32_ptr {
    pub __in_: *mut u32,
    pub __out_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    pub __in_: *mut *mut usize,
    pub __out_: *mut *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_usize_ptr_usize_ptr {
    pub __in_: *mut usize,
    pub __out_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    pub __in_: *mut *mut AllocationProfile_Node,
    pub __out_: *mut *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f830 {
    pub __in_: *mut CpuProfileDeoptFrame,
    pub __out_: *mut CpuProfileDeoptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0344 {
    pub __in_: *mut Isolate_UseCounterFeature,
    pub __out_: *mut Isolate_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_MemoryRange_ptr_b1f4 {
    pub __in_: *mut MemoryRange,
    pub __out_: back_insert_iterator_vector_MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0c40 {
    pub __in_: *mut AddressRegion,
    pub __out_: *mut AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2e7b {
    pub __in_: *mut Vector_const_u8,
    pub __out_: *mut Vector_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7d04 {
    pub __in_: *mut *mut ParallelItem,
    pub __out_: *mut *mut ParallelItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0264 {
    pub __in_: *mut AllocationCounter_AllocationObserverCounter,
    pub __out_: *mut AllocationCounter_AllocationObserverCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
    pub __in_: *mut *mut Cluster,
    pub __out_: *mut *mut Cluster,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ccca {
    pub __in_: *mut CompiledReplacement_ReplacementPart,
    pub __out_: *mut CompiledReplacement_ReplacementPart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f707 {
    pub __in_: *mut ContinuationRecord,
    pub __out_: *mut ContinuationRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d0bc {
    pub __in_: *mut *mut CpuProfile_SampleInfo,
    pub __out_: *mut *mut CpuProfile_SampleInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_40ad {
    pub __in_: *mut *mut DeoptimizationLiteral,
    pub __out_: *mut *mut DeoptimizationLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8b26 {
    pub __in_: *mut DirectHandleUnchecked_JSGeneratorObject,
    pub __out_: *mut DirectHandleUnchecked_JSGeneratorObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ce0b {
    pub __in_: *mut DirectHandleUnchecked_Map,
    pub __out_: *mut DirectHandleUnchecked_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e1c7 {
    pub __in_: *mut DirectHandleUnchecked_Object,
    pub __out_: *mut DirectHandleUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_60ae {
    pub __in_: *mut DirectHandleUnchecked_String_,
    pub __out_: *mut DirectHandleUnchecked_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a617 {
    pub __in_: *mut DirectHandleUnchecked_JSAny,
    pub __out_: *mut DirectHandleUnchecked_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Flag_ptr_Flag_ptr {
    pub __in_: *mut Flag,
    pub __out_: *mut Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_FrameSummary_ptr_993d {
    pub __in_: *mut FrameSummary,
    pub __out_: *mut FrameSummary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Name_ptr_Name_ptr {
    pub __in_: *mut FuncNameInferrer_Name,
    pub __out_: *mut FuncNameInferrer_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_52bd {
    pub __in_: *mut *mut GCRootsProvider,
    pub __out_: *mut *mut GCRootsProvider,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Handle_Map_ptr_Handle_Map_ptr {
    pub __in_: *mut Handle_Map,
    pub __out_: *mut Handle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fc06 {
    pub __in_: *mut *mut Handle_InState_SourceTextModule_5_6,
    pub __out_: *mut *mut Handle_InState_SourceTextModule_5_6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_53e1 {
    pub __in_: *mut Handle_Object,
    pub __out_: *mut Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b88b {
    pub __in_: *mut *mut Handle_TrustedObject,
    pub __out_: *mut *mut Handle_TrustedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9b12 {
    pub __in_: *mut *mut HeapEntry,
    pub __out_: *mut *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e4d9 {
    pub __in_: *mut *mut HeapGraphEdge,
    pub __out_: *mut *mut HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_efff {
    pub __in_: *mut *mut HeapObjectAllocationTracker,
    pub __out_: *mut *mut HeapObjectAllocationTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_93d2 {
    pub __in_: *mut HeapObjectReferenceType,
    pub __out_: *mut HeapObjectReferenceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
    pub __in_: *mut HeapObjectsMap_EntryInfo,
    pub __out_: *mut HeapObjectsMap_EntryInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_JsonProperty_ptr_814c {
    pub __in_: *mut JsonProperty,
    pub __out_: *mut JsonProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Label_ptr_ptr_Label_ptr_ptr {
    pub __in_: *mut *mut Label,
    pub __out_: *mut *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f698 {
    pub __in_: *mut *mut LargePage,
    pub __out_: *mut *mut LargePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
    pub __in_: *mut *mut LazyCompileDispatcher_Job,
    pub __out_: *mut *mut LazyCompileDispatcher_Job,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d19e {
    pub __in_: *mut *mut LocalHeap,
    pub __out_: *mut *mut LocalHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_29bb {
    pub __in_: *mut *mut LogEventListener,
    pub __out_: *mut *mut LogEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f99d {
    pub __in_: *mut MachineRepresentation,
    pub __out_: *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_MachineType_ptr_MachineType_ptr {
    pub __in_: *mut MachineType,
    pub __out_: *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7040 {
    pub __in_: *mut MemoryPool_PooledVirtualMemory,
    pub __out_: *mut MemoryPool_PooledVirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_05c8 {
    pub __in_: *mut *mut MutablePage,
    pub __out_: *mut *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dcc9 {
    pub __in_: *const *mut MutablePage,
    pub __out_: *mut *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_683b {
    pub __in_: *mut *mut NormalPage,
    pub __out_: *mut *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_PageIterator_d919 {
    pub __in_: PageIterator,
    pub __out_: back_insert_iterator_vector_NormalPage_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_05d4 {
    pub __in_: *mut Parser_ExportClauseData,
    pub __out_: *mut Parser_ExportClauseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_PooledPage_ptr_PooledPage_ptr {
    pub __in_: *mut PooledPage,
    pub __out_: *mut PooledPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1e5b {
    pub __in_: *const *mut ReadOnlyPage,
    pub __out_: *mut *mut ReadOnlyPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3a21 {
    pub __in_: *mut *mut SafepointTableBuilder_CompressedEntry,
    pub __out_: *mut *mut SafepointTableBuilder_CompressedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e258 {
    pub __in_: *mut Tagged_Context,
    pub __out_: *mut Tagged_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1bf5 {
    pub __in_: *mut Tagged_HeapObject,
    pub __out_: *mut Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Tagged_Map_ptr_Tagged_Map_ptr {
    pub __in_: *mut Tagged_Map,
    pub __out_: *mut Tagged_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c403 {
    pub __in_: *mut Tagged_NativeContext,
    pub __out_: *mut Tagged_NativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1fa1 {
    pub __in_: *mut Tagged_String_,
    pub __out_: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d73f {
    pub __in_: *mut TranslatedFrame,
    pub __out_: *mut TranslatedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9373 {
    pub __in_: *mut TranslatedValue,
    pub __out_: *mut TranslatedValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_982e {
    pub __in_: *mut *mut *mut TurbofanCompilationJob,
    pub __out_: *mut *mut *mut TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8c2d {
    pub __in_: *mut *mut TurbofanCompilationJob,
    pub __out_: __deque_iterator_31f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_deec {
    pub __in_: *mut *mut TurbofanCompilationJob,
    pub __out_: *mut *mut TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
    pub __in_: *mut *mut Zone,
    pub __out_: *mut *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Value_ptr_Value_ptr_b78d5 {
    pub __in_: *mut WasmIntoJSInlinerImpl_Value,
    pub __out_: *mut WasmIntoJSInlinerImpl_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_217f {
    pub __in_: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
    pub __out_: *mut *mut *mut crate::src::compiler::schedule::BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3ef7 {
    pub __in_: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    pub __out_: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f82d {
    pub __in_: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    pub __out_: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a75f {
    pub __in_: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    pub __out_: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_CaseInfo_ptr_2337 {
    pub __in_: *mut CaseInfo,
    pub __out_: __wrap_iter_CaseInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_CaseInfo_ptr_CaseInfo_ptr {
    pub __in_: *mut CaseInfo,
    pub __out_: *mut CaseInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4ed0 {
    pub __in_: *mut *mut ControlEquivalence_DFSStackEntry,
    pub __out_: *mut *mut ControlEquivalence_DFSStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7934 {
    pub __in_: *mut *mut *mut DeoptimizationExit,
    pub __out_: *mut *mut *mut DeoptimizationExit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Edge_ptr_Edge_ptr {
    pub __in_: *mut Edge,
    pub __out_: *mut Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4c46 {
    pub __in_: *mut *mut EffectGraphReducer_NodeState,
    pub __out_: *mut *mut EffectGraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ab66 {
    pub __in_: *mut *mut GraphReducer_NodeState,
    pub __out_: *mut *mut GraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_eae9 {
    pub __in_: *mut *mut Instruction,
    pub __out_: *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c888 {
    pub __in_: *mut InstructionOperand,
    pub __out_: *mut InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e726 {
    pub __in_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub __out_: back_insert_iterator_bf2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6091 {
    pub __in_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub __out_: *mut *mut InstructionScheduler_ScheduleGraphNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_MapRef_ptr_MapRef_ptr {
    pub __in_: *mut MapRef,
    pub __out_: *mut MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_542a {
    pub __in_: *mut *mut MoveOperands,
    pub __out_: *mut *mut MoveOperands,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Node_ptr_ptr_ptr_9dcd {
    pub __in_: *mut *mut *mut Node,
    pub __out_: *mut *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    pub __in_: *mut *mut Node,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    pub __in_: *const *mut Node,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e3ab {
    pub __in_: *mut *mut ObjectData,
    pub __out_: *mut *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4353 {
    pub __in_: *mut *mut RepresentationSelector_NodeState,
    pub __out_: *mut *mut RepresentationSelector_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3625 {
    pub __in_: *mut *mut RpoNumber,
    pub __out_: *mut *mut RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_UseInterval_ptr_UseInterval_ptr {
    pub __in_: *mut UseInterval,
    pub __out_: *mut UseInterval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d0de {
    pub __in_: *mut *mut UsePosition,
    pub __out_: *mut *mut UsePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
    pub __in_: *mut *mut Block,
    pub __out_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e688 {
    pub __in_: *const *mut Block,
    pub __out_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Instr_ptr_Instr_ptr {
    pub __in_: *mut FrameStateData_Instr,
    pub __out_: *mut FrameStateData_Instr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_537e {
    pub __in_: *mut MemoryRepresentation,
    pub __out_: *mut MemoryRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    pub __in_: *mut *mut OpIndex,
    pub __out_: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_OpIndex_ptr_OpIndex_ptr {
    pub __in_: *mut OpIndex,
    pub __out_: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_46a3 {
    pub __in_: *mut RegisterRepresentation,
    pub __out_: *mut RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2e9b {
    pub __in_: *mut *mut SnapshotTable_bool_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_bool_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_94b5 {
    pub __in_: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c155 {
    pub __in_: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e962 {
    pub __in_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    pub __out_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_68b3 {
    pub __in_: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f59a {
    pub __in_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    pub __out_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0ea0 {
    pub __in_: *mut *mut SnapshotTable_8e6a_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_8e6a_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a235 {
    pub __in_: *mut *mut SnapshotTable_Type_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_Type_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8d5c {
    pub __in_: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_5ca1d {
    pub __in_: *mut FieldValuesTable_Snapshot,
    pub __out_: *mut FieldValuesTable_Snapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f5a7 {
    pub __in_: *mut *mut FieldValuesTable_SnapshotData,
    pub __out_: *mut *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_b38d9 {
    pub __in_: *mut SnapshotTable_ValueType_Snapshot,
    pub __out_: *mut SnapshotTable_ValueType_Snapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_535d {
    pub __in_: *mut *mut SnapshotTable_ValueType_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_ValueType_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b64d {
    pub __in_: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_bool_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2efa {
    pub __in_: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a4b9 {
    pub __in_: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_026b {
    pub __in_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    pub __out_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3ffb {
    pub __in_: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    pub __out_: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2a09 {
    pub __in_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    pub __out_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a148 {
    pub __in_: *mut *mut SnapshotTableEntry_9c35,
    pub __out_: *mut *mut SnapshotTableEntry_9c35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e9af {
    pub __in_: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_Type_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6eed {
    pub __in_: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7d22 {
    pub __in_: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    pub __out_: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9723 {
    pub __in_: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Case_ptr_Case_ptr {
    pub __in_: *mut SwitchOp_Case,
    pub __out_: *mut SwitchOp_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Type_ptr_Type_ptr {
    pub __in_: *mut crate::src::compiler::turboshaft::types::Type,
    pub __out_: *mut crate::src::compiler::turboshaft::types::Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_BigInt_ptr_V_BigInt_ptr {
    pub __in_: *mut V_BigInt,
    pub __out_: *mut V_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Boolean_ptr_V_Boolean_ptr {
    pub __in_: *mut V_Boolean,
    pub __out_: *mut V_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_HeapObject_ptr_2457 {
    pub __in_: *mut V_HeapObject,
    pub __out_: *mut V_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6698 {
    pub __in_: *mut V_InternalizedString,
    pub __out_: *mut V_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Map_ptr_V_Map_ptr {
    pub __in_: *mut V_Map,
    pub __out_: *mut V_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Object_ptr_OpIndex_ptr {
    pub __in_: *mut V_Object,
    pub __out_: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Object_ptr_V_Object_ptr {
    pub __in_: *mut V_Object,
    pub __out_: *mut V_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Smi_ptr_V_Smi_ptr {
    pub __in_: *mut V_Smi,
    pub __out_: *mut V_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_String__ptr_V_String__ptr {
    pub __in_: *mut V_String_,
    pub __out_: *mut V_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_91d0 {
    pub __in_: *mut V_4d42,
    pub __out_: *mut V_4d42,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dc2b {
    pub __in_: *mut V_Union_HeapNumber_Undefined,
    pub __out_: *mut V_Union_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_563d {
    pub __in_: *mut V_Union_Smi_HeapNumber_Undefined,
    pub __out_: *mut V_Union_Smi_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Number_ptr_V_Number_ptr {
    pub __in_: *mut V_Number,
    pub __out_: *mut V_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d7aa {
    pub __in_: *mut V_WasmFuncRef,
    pub __out_: *mut V_WasmFuncRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Any_ptr_V_Any_ptr {
    pub __in_: *mut V_Any,
    pub __out_: *mut V_Any,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Float64_ptr_V_Float64_ptr {
    pub __in_: *mut V_Float64,
    pub __out_: *mut V_Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Word32_ptr_V_Word32_ptr {
    pub __in_: *mut V_Word32,
    pub __out_: *mut V_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_V_Word64_ptr_V_Word64_ptr {
    pub __in_: *mut V_Word64,
    pub __out_: *mut V_Word64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3ac8 {
    pub __in_: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    pub __out_: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_DotCandidate_ptr_47ec {
    pub __in_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub __out_: *mut WasmShuffleAnalyzer_DotCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c592 {
    pub __in_: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    pub __out_: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_62d3 {
    pub __in_: *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub __out_: *mut WasmShuffleAnalyzer_ShuffleWindow,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_215e {
    pub __in_: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub __out_: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Move_ptr_Move_ptr {
    pub __in_: *mut ExceptionHandlerTrampolineBuilder_Move,
    pub __out_: *mut ExceptionHandlerTrampolineBuilder_Move,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bbb5 {
    pub __in_: *mut *mut BasicBlock,
    pub __out_: *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0651 {
    pub __in_: *const *mut BasicBlock,
    pub __out_: *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4002 {
    pub __in_: *mut *mut ControlNode,
    pub __out_: *mut *mut ControlNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bb83 {
    pub __in_: *mut *mut InlinedAllocation,
    pub __out_: *mut *mut InlinedAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_81c8 {
    pub __in_: *mut *mut KnaMap_58f6_LeafNode,
    pub __out_: *mut *mut KnaMap_58f6_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cbe7 {
    pub __in_: *mut *mut KnaMap_58f6_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_58f6_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_cc15 {
    pub __in_: *mut *mut KnaMap_0f6e_LeafNode,
    pub __out_: *mut *mut KnaMap_0f6e_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d874 {
    pub __in_: *mut *mut KnaMap_0f6e_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_0f6e_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_65d8 {
    pub __in_: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub __out_: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5930 {
    pub __in_: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_5660 {
    pub __in_: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    pub __out_: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d06c {
    pub __in_: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_dac5 {
    pub __in_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub __out_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5443 {
    pub __in_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_c1c5 {
    pub __in_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub __out_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a253 {
    pub __in_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2319 {
    pub __in_: *mut *mut *mut LoopEffects,
    pub __out_: *mut *mut *mut LoopEffects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d65c {
    pub __in_: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    pub __out_: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d2db {
    pub __in_: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub __out_: *mut MaglevPhiRepresentationSelector_UntaggingKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    pub __in_: *mut *mut crate::src::maglev::maglev_ir::Node,
    pub __out_: *mut *mut crate::src::maglev::maglev_ir::Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4fa3 {
    pub __in_: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    pub __out_: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8d39 {
    pub __in_: *const *mut SubgraphBase_3fd1_Variable,
    pub __out_: *mut *mut SubgraphBase_3fd1_Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_23f2 {
    pub __in_: *mut *mut ValueNode,
    pub __out_: *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c0b7 {
    pub __in_: *const *mut ValueNode,
    pub __out_: *mut *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bf4b {
    pub __in_: *mut CharacterRange,
    pub __out_: *mut CharacterRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Interval_ptr_Interval_ptr {
    pub __in_: *mut Interval,
    pub __out_: *mut Interval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    pub __in_: *mut *mut Tree,
    pub __out_: *mut *mut Tree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Value_ptr_Value_ptr_46cb2 {
    pub __in_: *mut Value,
    pub __out_: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ca00 {
    pub __in_: *mut WeakScriptHandle,
    pub __out_: *mut WeakScriptHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_CallTarget_ptr_CallTarget_ptr {
    pub __in_: *mut CallTarget,
    pub __out_: *mut CallTarget,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Value_ptr_Value_ptr_1260b {
    pub __in_: *mut ConstantExpressionInterface_Value,
    pub __out_: *mut ConstantExpressionInterface_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d763 {
    pub __in_: *mut DebugInfoImpl_CachedDebuggingCode,
    pub __out_: *mut DebugInfoImpl_CachedDebuggingCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
    pub __in_: *mut DebugSideTable_Entry_Value,
    pub __out_: *mut DebugSideTable_Entry_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_aa10 {
    pub __in_: *mut DeserializationUnit,
    pub __out_: *mut DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1101 {
    pub __in_: *mut LiftoffRegister,
    pub __out_: *mut LiftoffRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Slot_ptr_Slot_ptr {
    pub __in_: *mut LiftoffStackSlots_Slot,
    pub __out_: *mut LiftoffStackSlots_Slot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_654a {
    pub __in_: *mut LiftoffVarState,
    pub __out_: *mut LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_59cd {
    pub __in_: *mut UnpublishedWasmCode,
    pub __out_: *mut UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ValueType_ptr_ValueType_ptr {
    pub __in_: *mut ValueType,
    pub __out_: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmCode_ptr_ptr_36d3 {
    pub __in_: *mut *mut WasmCode,
    pub __out_: *mut *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4fb4 {
    pub __in_: *mut WasmCompilationUnit,
    pub __out_: *mut WasmCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmExport_ptr_33b2 {
    pub __in_: *mut WasmExport,
    pub __out_: __wrap_iter_WasmExport_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmExport_ptr_WasmExport_ptr {
    pub __in_: *mut WasmExport,
    pub __out_: *mut WasmExport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
    pub __in_: *mut *mut Sampler,
    pub __out_: *mut *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    pub __in_: *mut *mut State,
    pub __out_: *mut *mut State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_String16_ptr_String16_ptr {
    pub __in_: *mut String16,
    pub __out_: *mut String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_391a {
    pub __in_: *mut *mut V8DebuggerAgentImpl_CachedScript,
    pub __out_: *mut *mut V8DebuggerAgentImpl_CachedScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d17a {
    pub __in_: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    pub __out_: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fb10 {
    pub __in_: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    pub __out_: *mut V8ProfilerAgentImpl_ProfileDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fn_ptr_fn_ptr {
    pub __in_: *mut Option<unsafe fn(*mut Isolate)>,
    pub __out_: *mut Option<unsafe fn(*mut Isolate)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_fn_ptr_fn_ptr {
    pub __in_: *const Option<unsafe fn(*mut Isolate)>,
    pub __out_: *mut Option<unsafe fn(*mut Isolate)>,
}
