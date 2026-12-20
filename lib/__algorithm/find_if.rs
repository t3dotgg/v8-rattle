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

use crate::experimental::redline::core_::builder::PrivateName;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_inspector::V8StackTraceId;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__algorithm::all_of::{
    __all_of_3e0a_Lambda, __all_of_6fb8_Lambda, __all_of_7852_Lambda, __all_of_7e2e_Lambda, __all_of_Lambda,
    __all_of_e494_Lambda,
};
use crate::lib::__algorithm::find::{
    __find_generic_288f_Lambda, __find_generic_715b_Lambda, __find_generic_Lambda,
    __find_generic_string_ptr_acbf_Lambda,
};
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_b415, __hash_node_e3c2};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_eba5};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_DictionaryValue, unique_ptr_HeapSnapshot,
    unique_ptr_array_PersistentNode_256,
};
use crate::lib::__memory::valid_range::{__Cr___assume_valid_range_T_T_56_04ffb, __Cr___assume_valid_range_T_T_56_eac0f};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_9905,
    __tree_const_iterator_u8_7503,
};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_EffectHandler_ref_88_0fcfb, __Cr___invoke_Lambda_ref_EffectHandler_ref_88_173ab,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_88_28347, __Cr___invoke_Lambda_ref_EffectHandler_ref_88_954bb,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_88_ceeab, __Cr___invoke_Lambda_ref_EffectHandler_ref_88_e35dd,
    __Cr___invoke_Lambda_ref_MapRef_ref_88_09679, __Cr___invoke_Lambda_ref_MapRef_ref_88_96cff,
    __Cr___invoke_Lambda_ref_MapRef_ref_88_bc237, __Cr___invoke_Lambda_ref_MapRef_ref_88_f2563,
    __Cr___invoke_Lambda_ref_OpIndex_ref_88_f2583, __Cr___invoke_Lambda_ref_T_88_6bd59,
    __Cr___invoke_Lambda_ref_T_88_b35d5, __Cr___invoke_Lambda_ref_T_88_b5213, __Cr___invoke_Lambda_ref_T_88_e2c8b,
    __Cr___invoke_Lambda_ref_T_88_e35e3, __Cr___invoke_Lambda_ref_u8_ref_88_11991,
    __invoke_Lambda_ref_CatchCase_ref_88, __invoke_Lambda_ref_pair_fn_void_ptr_ref_88,
    __invoke_Lambda_ref_string_ref_88, __invoke_Lambda_ref_usize_ref_88, __invoke___identity_ref,
    __invoke_identity_ref,
};
use crate::lib::__utility::pair::pair;
use crate::lib::deque::{
    __Cr_op_eq_T_T_4611b, __Cr_op_eq_T_T_74c59, __deque_iterator_31f5, __deque_iterator_437e,
    __deque_iterator_CachedScript_11ce, __deque_iterator_SampleInfo_a0b5,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator};
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::compiler::backend::instruction::{
    InstructionOperand, InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber,
};
use crate::src::compiler::backend::register_allocator::{
    LiveRange_NextEndAfter_Lambda, LiveRange_NextRegisterPosition_Lambda, LiveRange_NextStartAfter_Lambda,
    LiveRange_NextUsePositionRegisterIsBeneficial_Lambda, LiveRange_NextUsePositionSpillDetrimental_Lambda,
    OperandAssigner_AssignSpillSlots_Lambda, SpillRange, TopLevelLiveRange_AddUsePosition_Lambda, UseInterval,
    UsePosition,
};
use crate::src::compiler::backend::x64::code_generator_x64::SetupSimd256ImmediateInRegister_Lambda;
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    InstructionSelector_VisitS256Const_Lambda_1226, InstructionSelector_VisitS256Const_Lambda_1231,
};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::{AnyMapIsHeapNumber_Lambda, MapRef};
use crate::src::compiler::js_call_reducer::IteratingArrayBuiltinHelper_ctor_Lambda;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda;
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesUnsafe_Lambda, MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::property_access_builder::PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_728f_SplitEdge_Lambda, Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
    Assembler_GraphVisitor_5b86_SplitEdge_Lambda, Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
    turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9, turboshaft_Assembler_SplitEdge_Lambda_6311_23121,
    turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b, turboshaft_Assembler_SplitEdge_Lambda_6311_3092d,
    turboshaft_Assembler_SplitEdge_Lambda_6311_90421, turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_TryMatchHeapObject_Lambda;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::operations::{EffectHandler, IsUnlikelySuccessor_Lambda, SwitchOp_Case};
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_61;
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_ProductSet_Lambda_496, FloatOperationTyper_ProductSet_Lambda_499,
    FloatOperationTyper_Set_Lambda_427, FloatOperationTyper_Set_Lambda_430,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda, OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    OptimizingCompileInputQueue_Prioritize_Lambda_397, OptimizingCompileInputQueue_Prioritize_Lambda_407,
};
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_7828e,
    __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_edee3,
    __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_1d328,
    __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_24bd8,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299,
    __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_078d9,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_131bd,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_1e32e,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_691ea,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_aa3c5,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_78cc3,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_b8acd,
    __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_db407,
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
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_1fc89,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_d1277,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb, __invoke_Lambda_ref_0967,
    __invoke_Lambda_ref_196c, __invoke_Lambda_ref_19b7, __invoke_Lambda_ref_1e95, __invoke_Lambda_ref_28ec,
    __invoke_Lambda_ref_44af, __invoke_Lambda_ref_4674, __invoke_Lambda_ref_5ac0, __invoke_Lambda_ref_5d9e,
    __invoke_Lambda_ref_637d, __invoke_Lambda_ref_668d, __invoke_Lambda_ref_7b1b, __invoke_Lambda_ref_8795,
    __invoke_Lambda_ref_9be4, __invoke_Lambda_ref_BasePage_ptr_ref, __invoke_Lambda_ref_Case_ref,
    __invoke_Lambda_ref_Cluster_ptr_ref, __invoke_Lambda_ref_Isolate_ptr_ref, __invoke_Lambda_ref_LargePage_ptr_ref,
    __invoke_Lambda_ref_PreFinalizer_ref, __invoke_Lambda_ref_RpoNumber_ref, __invoke_Lambda_ref_SampleInfo_ref,
    __invoke_Lambda_ref_SpillRange_ptr_ref, __invoke_Lambda_ref_String16_ref, __invoke_Lambda_ref_SweepingState_ref,
    __invoke_Lambda_ref_ValueNode_ptr_ref, __invoke_Lambda_ref_WasmDataSegment_ref, __invoke_Lambda_ref_WasmMemory_ref,
    __invoke_Lambda_ref_WeakScriptHandle_ref, __invoke_Lambda_ref_a593, __invoke_Lambda_ref_b12e,
    __invoke_Lambda_ref_c3ba, __invoke_Lambda_ref_ca18, __invoke_Lambda_ref_cda5, __invoke_Lambda_ref_cee3,
    __invoke_Lambda_ref_d9c3, __invoke_Lambda_ref_d9f3, __invoke_Lambda_ref_ef50, __invoke_Lambda_ref_f180,
    __invoke_Lambda_ref_ff33, __invoke_Lambda_ref_fn_ref, __invoke_Lambda_ref_i8_ref, __invoke_Lambda_ref_string_ref,
};
use crate::src::execution::isolate::{Isolate, Isolate_CompactMicrotaskQueues_Lambda};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::allocation_observer::{
    AllocationCounter_AllocationObserverCounter, AllocationCounter_InvokeAllocationObservers_Lambda,
    AllocationCounter_RemoveAllocationObserver_Lambda,
};
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::persistent_node::PersistentRegionBase_Iterate_Lambda;
use crate::src::heap::cppgc_internal::prefinalizer_handler::{PreFinalizer, PreFinalizerHandler_InvokePreFinalizers_Lambda};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{
    PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932, Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda, SweepingState,
};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_FindCallback_Lambda, GCCallbacks_CallbackData,
    GCCallbacks_FindCallback_Lambda,
};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, MarkingWorklists_Local_PopContext_Lambda_228, MarkingWorklists_Local_PopContext_Lambda_246,
};
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda, MemoryPool_PooledVirtualMemory, PooledPage,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::V8Debugger_asyncParentFor_Lambda;
use crate::src::inspector::v8_debugger_agent_impl::{
    V8DebuggerAgentImpl_CachedScript, V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
    V8DebuggerAgentImpl_getScriptSource_Lambda,
};
use crate::src::json::json_parser::{JsonParser_GetNextNonWhitespaceToken_Lambda, JsonParser_ScanJsonPropertyKey_Lambda};
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesUnsafe_Lambda, MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_RequestedMapsAdmitSmis_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ResolveLoopHeader_Lambda;
use crate::src::maglev::maglev_reducer::{
    IsSmallFunction_Lambda, MaglevReducer_TryFoldTestUndetectable_Lambda,
    MaglevReducer_TryReduceMapIteratorCreation_Lambda,
};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::parsing::scanner::{
    Scanner_ScanIdentifierOrKeywordInner_Lambda_286, Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    Scanner_ScanString_Lambda_576, Scanner_ScanString_Lambda_580, Scanner_SkipMultiLineComment_Lambda_392,
    Scanner_SkipMultiLineComment_Lambda_417, Scanner_SkipSingleLineComment_Lambda, Scanner_SkipWhiteSpace_Lambda,
    Utf16CharacterStream_AdvanceUntilRange_Lambda, Utf16CharacterStream_AdvanceUntil_Lambda,
};
use crate::src::profiler::heap_profiler::HeapProfiler_RemoveSnapshot_Lambda;
use crate::src::profiler::profile_generator::{
    CpuProfile_SampleInfo, CpuProfile_StreamPendingTraceEvents_Lambda, CpuProfilesCollection_Lookup_Lambda,
    CpuProfilesCollection_RemoveProfile_Lambda, CpuProfilesCollection_StopProfiling_Lambda,
};
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_SortClusters_Lambda_150, Cluster};
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_ReturnImpl_Lambda, LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::function_body_decoder_impl::{CatchCase, WasmFullDecoder_HasCatchAll_Lambda};
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::module_compiler::CompilationStateImpl_TriggerCallbacks_Lambda;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::{
    WasmEngine_GetOrCreateScript_Lambda, WasmEngine_RemoveIsolate_Lambda_call_Lambda, WeakScriptHandle,
};
use crate::src::wasm::wasm_module::WasmMemory;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::third_party::inspector_protocol::crdtp::json::JSONEncoder_HandleString8_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::FreePrivateName_Lambda;
#[cfg(feature = "redline")]
use crate::lib::__type_traits::invoke::__invoke_Lambda_ref_PrivateName_ref_88;

#[inline]
pub unsafe fn __find_if_const_bool_ptr_e9c9(
    mut __first: *const bool,
    mut __last: *const bool,
    __pred: *mut __all_of_Lambda<*const bool, all_of_Vector_const_bool_Lambda>,
    __proj: __identity,
) -> *const bool {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const bool>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_2a292(
            __pred,
            *__invoke___identity_ref::<*const bool>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_T_T_Lambda_ref___identity_ref_26_2a10f(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut __find_generic_Lambda<*const u16, u16>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_b35d5(__pred, *__invoke___identity_ref::<*const u16>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_T_T_Lambda_ref___identity_ref_26_7426f<T: Copy>(
    mut __first: *const *const T,
    mut __last: *const *const T,
    __pred: *mut __find_generic_Lambda<*const *const T, *const T>,
    __proj: __identity,
) -> *const *const T {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *const T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_e35e3::<*const *const T, T>(
            __pred,
            *__invoke___identity_ref::<*const *const T>(__proj, __first),
        ) {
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
    __pred: *mut JsonParser_GetNextNonWhitespaceToken_Lambda<u8>,
    __proj: *mut __identity,
) -> *const u8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_d1277(
            __pred,
            *__invoke___identity_ref::<*const u8>(*__proj, __first),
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
    __pred: *mut JsonParser_ScanJsonPropertyKey_Lambda<u8>,
    __proj: *mut __identity,
) -> *const u8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa(
            __pred,
            *__invoke___identity_ref::<*const u8>(*__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6114>,
    __proj: __identity,
) -> *const u8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6116>,
    __proj: __identity,
) -> *const u8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*const u8, i8>,
    __proj: __identity,
) -> *const u8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const usize, SparseBitVector_Segment_empty_Lambda>,
    __proj: __identity,
) -> *const usize {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const usize>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb(
            __pred,
            *__invoke___identity_ref::<*const usize>(__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*const usize, usize>,
    __proj: __identity,
) -> *const usize {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const usize>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_usize_ref_88::<*const usize>(
            __pred,
            *__invoke___identity_ref::<*const usize>(__proj, __first),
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
    __pred: *mut JsonParser_GetNextNonWhitespaceToken_Lambda<u16>,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2(
            __pred,
            *__invoke___identity_ref::<*const u16>(*__proj, __first),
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
    __pred: *mut JsonParser_ScanJsonPropertyKey_Lambda<u16>,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320(
            __pred,
            *__invoke___identity_ref::<*const u16>(*__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    >,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_1fc89(
            __pred,
            *__invoke___identity_ref::<*const u16>(*__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanString_Lambda_576,
        Scanner_ScanString_Lambda_580,
    >,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_392>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipSingleLineComment_Lambda>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipWhiteSpace_Lambda>,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea(
            __pred,
            *__invoke___identity_ref::<*const u16>(*__proj, __first),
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
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_417>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*const u16, i8>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
        ) {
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
    __Cr___assume_valid_range_T_T_56_04ffb::<*const MapRef>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_b8acd(
            __pred,
            *__invoke___identity_ref::<*const MapRef>(*__proj, __first),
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
    __pred: *mut KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<base_Vector_d161b<MapRef>>,
    __proj: *mut __identity,
) -> *const MapRef {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const MapRef>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_09679::<base_Vector_d161b<MapRef>>(
            __pred,
            *__invoke___identity_ref::<*const MapRef>(*__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*const MapRef, MapRef>,
    __proj: *mut __identity,
) -> *const MapRef {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const MapRef>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_96cff::<*const MapRef>(
            __pred,
            *__invoke___identity_ref::<*const MapRef>(*__proj, __first),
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
    __Cr___assume_valid_range_T_T_56_04ffb::<*const OpIndex>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_db407(
            __pred,
            *__invoke___identity_ref::<*const OpIndex>(*__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda>,
    __proj: __identity,
) -> *const OpIndex {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const OpIndex>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016(
            __pred,
            *__invoke___identity_ref::<*const OpIndex>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_OpIndex_ptr<T: Copy>(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>>,
    __proj: *mut __identity,
) -> *const OpIndex {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const OpIndex>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_88_f2583::<T>(
            __pred,
            *__invoke___identity_ref::<*const OpIndex>(*__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*const OpIndex, OpIndex>,
    __proj: __identity,
) -> *const OpIndex {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const OpIndex>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b(
            __pred,
            *__invoke___identity_ref::<*const OpIndex>(__proj, __first),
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
    __proj: __identity,
) -> *const ValueType {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const ValueType>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_c7016(
            __pred,
            *__invoke___identity_ref::<*const ValueType>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const ValueType, GenerateStructNewInitExpr_Lambda>,
    __proj: __identity,
) -> *const ValueType {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const ValueType>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_b1334(
            __pred,
            *__invoke___identity_ref::<*const ValueType>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const ValueType, BodyGen_new_object_Lambda>,
    __proj: __identity,
) -> *const ValueType {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const ValueType>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_33cd5(
            __pred,
            *__invoke___identity_ref::<*const ValueType>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*const ValueType, BodyGen_GenerateRef_Lambda>,
    __proj: __identity,
) -> *const ValueType {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const ValueType>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_0d37a(
            __pred,
            *__invoke___identity_ref::<*const ValueType>(__proj, __first),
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
    __proj: __identity,
) -> *const WasmModuleBuilder_WasmDataSegment {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const WasmModuleBuilder_WasmDataSegment>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_WasmDataSegment_ref(
            __pred,
            __invoke___identity_ref::<*const WasmModuleBuilder_WasmDataSegment>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_T_T_Lambda_ref___identity_ref_26_568c3<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __pred: *mut __find_generic_Lambda<*mut *mut T, *mut T>,
    __proj: __identity,
) -> *mut *mut T {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_e2c8b::<*mut *mut T, T>(
            __pred,
            *__invoke___identity_ref::<*mut *mut T>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_T_T_Lambda_ref___identity_ref_26_96885<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __pred: *mut __find_generic_Lambda<*mut *mut T, *mut U>,
    __proj: __identity,
) -> *mut *mut T {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_b5213::<T, U>(__pred, *__invoke___identity_ref::<*mut *mut T>(__proj, __first))
        {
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
    __pred: *mut __find_generic_Lambda<*const *mut BasePage, *mut BasePage>,
    __proj: __identity,
) -> *const *mut BasePage {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *mut BasePage>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_e2c8b::<*const *mut BasePage, BasePage>(
            __pred,
            *__invoke___identity_ref::<*const *mut BasePage>(__proj, __first),
        ) {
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
    __pred: *mut __find_generic_Lambda<*mut *mut StatsCollector_AllocationObserver, *mut rt::c_void>,
    __proj: __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut StatsCollector_AllocationObserver>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_f180(
            __pred,
            *__invoke___identity_ref::<*mut *mut StatsCollector_AllocationObserver>(__proj, __first),
        ) {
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
    while !__Cr_op_eq_T_T_74c59::<pair<i32, V8StackTraceId>>(__first, __last) {
        if __invoke_Lambda_ref_c3ba(
            __pred,
            __invoke___identity_ref::<*const pair<i32, V8StackTraceId>>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_437e::__Cr_op_inc_7c36d::<12>(&raw mut __first);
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
    while !__Cr_op_eq_T_T_4611b::<CpuProfile_SampleInfo>(__first, __last) {
        if __invoke_Lambda_ref_SampleInfo_ref(
            __pred,
            __invoke___identity_ref::<*mut CpuProfile_SampleInfo>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_SampleInfo_a0b5::__Cr_op_inc_f0405::<9>(&raw mut __first);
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
    while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __last) {
        if __invoke_Lambda_ref_4674(
            __pred,
            *__invoke___identity_ref::<*mut *mut TurbofanCompilationJob>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut __first);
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
    while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __last) {
        if __invoke_Lambda_ref_5d9e(
            __pred,
            *__invoke___identity_ref::<*mut *mut TurbofanCompilationJob>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut __first);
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
    while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __last) {
        if __invoke_Lambda_ref_44af(
            __pred,
            *__invoke___identity_ref::<*mut *mut TurbofanCompilationJob>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut __first);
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
    while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __last) {
        if __invoke_Lambda_ref_19b7(
            __pred,
            *__invoke___identity_ref::<*mut *mut TurbofanCompilationJob>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3935(
    mut __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    __pred: *mut V8DebuggerAgentImpl_getScriptSource_Lambda,
    __proj: __identity,
) -> __deque_iterator_CachedScript_11ce {
    while !__Cr_op_eq_T_T_4611b::<V8DebuggerAgentImpl_CachedScript>(__first, __last) {
        if __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_edee3(
            __pred,
            __invoke___identity_ref::<*mut V8DebuggerAgentImpl_CachedScript>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_CachedScript_11ce::__Cr_op_inc_f0405::<5>(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_bb14(
    mut __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    __pred: *mut V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
    __proj: __identity,
) -> __deque_iterator_CachedScript_11ce {
    while !__Cr_op_eq_T_T_4611b::<V8DebuggerAgentImpl_CachedScript>(__first, __last) {
        if __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_7828e(
            __pred,
            __invoke___identity_ref::<*mut V8DebuggerAgentImpl_CachedScript>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_CachedScript_11ce::__Cr_op_inc_f0405::<5>(&raw mut __first);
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
    while __Cr_op_ne_T_T_abc4b::<*mut Isolate, *mut Isolate>(__first, __last) {
        if __invoke_Lambda_ref_Isolate_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*const *mut Isolate>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __hash_const_iterator_b415::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7c3d(
    mut __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __proj: *mut __identity,
) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>> {
    while !__Cr_op_eq_T_T_7a4cb::<usize, u32>(__first, __last) {
        if __invoke_Lambda_ref_cda5(
            __pred,
            *__invoke___identity_ref::<*const pair<usize, u32>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6bfb(
    mut __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __proj: *mut __identity,
) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>> {
    while !__Cr_op_eq_T_T_7a4cb::<usize, u32>(__first, __last) {
        if __invoke_Lambda_ref_ff33(
            __pred,
            *__invoke___identity_ref::<*const pair<usize, u32>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::op_inc(&raw mut __first);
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
    while __Cr_op_ne_T_T_76893::<
        tuple_ValueNode_ptr_i32,
        __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
    >(__first, __last)
    {
        if __invoke_Lambda_ref_ca18(
            __pred,
            __invoke___identity_ref::<*const tuple_ValueNode_ptr_i32>(
                __proj,
                __tree_const_iterator_9905::__Cr_op_deref_const_5e1ef(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_9905::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4f9e(
    mut __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    >,
    __proj: __identity,
) -> __tree_const_iterator_u8_7503 {
    while __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299(
            __pred,
            *__invoke___identity_ref::<*const ElementsKind>(
                __proj,
                __tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_u8_7503::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3de4(
    mut __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda>,
    __proj: __identity,
) -> __tree_const_iterator_u8_7503 {
    while __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28(
            __pred,
            *__invoke___identity_ref::<*const ElementsKind>(
                __proj,
                __tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_u8_7503::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_792d(
    mut __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    >,
    __proj: __identity,
) -> __tree_const_iterator_u8_7503 {
    while __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71(
            __pred,
            *__invoke___identity_ref::<*const ElementsKind>(
                __proj,
                __tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_u8_7503::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_96dc(
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __pred: *mut NormalizePhaseName_Lambda_61,
    __proj: __identity,
) -> __wrap_iter<*mut i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        if __invoke_Lambda_ref_i8_ref(__pred, *__invoke___identity_ref::<*mut i8>(__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_if___wrap_iter_const_PrivateName_ptr<const N: usize>(
    mut __first: __wrap_iter<*const PrivateName>,
    mut __last: __wrap_iter<*const PrivateName>,
    __pred: *mut FreePrivateName_Lambda<N>,
    __proj: __identity,
) -> __wrap_iter<*const PrivateName> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const PrivateName>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<PrivateName>(__first, __last) {
        if __invoke_Lambda_ref_PrivateName_ref_88::<N>(
            __pred,
            __invoke___identity_ref::<*const PrivateName>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const PrivateName>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_67d2(
    mut __first: __wrap_iter<*const u8>,
    mut __last: __wrap_iter<*const u8>,
    __pred: *mut GetWindows_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const u8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const u8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if___wrap_iter_const_u8_ptr<T: Copy>(
    mut __first: __wrap_iter<*const u8>,
    mut __last: __wrap_iter<*const u8>,
    __pred: *mut __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>>,
    __proj: __identity,
) -> __wrap_iter<*const u8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const u8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_88_11991::<T>(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_46dc(
    mut __first: __wrap_iter<*const u8>,
    mut __last: __wrap_iter<*const u8>,
    __pred: *mut __all_of_7852_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const u8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const u8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37(
            __pred,
            *__invoke___identity_ref::<*const u8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_42d3(
    mut __first: __wrap_iter<*const u32>,
    mut __last: __wrap_iter<*const u32>,
    __pred: *mut __all_of_6fb8_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const u32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const u32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<u32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe(
            __pred,
            *__invoke___identity_ref::<*const u32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_506a(
    mut __first: __wrap_iter<*const ContextWorklistPair>,
    mut __last: __wrap_iter<*const ContextWorklistPair>,
    __pred: *mut __all_of_3e0a_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const ContextWorklistPair> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const ContextWorklistPair>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<ContextWorklistPair>(__first, __last) {
        if __invoke_Lambda_ref_a593(
            __pred,
            *__invoke___identity_ref::<*const ContextWorklistPair>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const ContextWorklistPair>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6d13(
    mut __first: __wrap_iter<*const WasmMemory>,
    mut __last: __wrap_iter<*const WasmMemory>,
    __pred: *mut WasmTrustedInstanceData_New_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const WasmMemory> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const WasmMemory>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<WasmMemory>(__first, __last) {
        if __invoke_Lambda_ref_WasmMemory_ref(
            __pred,
            __invoke___identity_ref::<*const WasmMemory>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const WasmMemory>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7ce1(
    mut __first: __wrap_iter<*mut SweepingState>,
    mut __last: __wrap_iter<*mut SweepingState>,
    __pred: *mut Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut SweepingState> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut SweepingState>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<SweepingState>(__first, __last) {
        if __invoke_Lambda_ref_SweepingState_ref(
            __pred,
            __invoke___identity_ref::<*mut SweepingState>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut SweepingState>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3f5c(
    mut __first: __wrap_iter<*mut *mut BasePage>,
    mut __last: __wrap_iter<*mut *mut BasePage>,
    __pred: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut BasePage> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut BasePage>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut BasePage>(__first, __last) {
        if __invoke_Lambda_ref_BasePage_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut BasePage>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut BasePage>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d286(
    mut __first: __wrap_iter_eba5,
    mut __last: __wrap_iter_eba5,
    __pred: *mut Isolate_CompactMicrotaskQueues_Lambda,
    __proj: __identity,
) -> __wrap_iter_eba5 {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__first, __last) {
        if __invoke_Lambda_ref_d9f3(
            __pred,
            __invoke___identity_ref::<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(
                __proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_eba5::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0496(
    mut __first: __wrap_iter<*const *mut FreeList_Entry>,
    mut __last: __wrap_iter<*const *mut FreeList_Entry>,
    __pred: *mut __all_of_e494_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const *mut FreeList_Entry> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const *mut FreeList_Entry>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<*mut FreeList_Entry>(__first, __last) {
        if __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3(
            __pred,
            *__invoke___identity_ref::<*const *mut FreeList_Entry>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const *mut FreeList_Entry>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_af63(
    mut __first: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_Set_Lambda_427<64>,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f64>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_6503a(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b03b(
    mut __first: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_Set_Lambda_430<64>,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f64>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_76e94(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_947a(
    mut __first: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_496<64>,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f64>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_5ca21(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_37e8(
    mut __first: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_499<64>,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f64>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_a64c8(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2178(
    mut __first: __wrap_iter<*mut f32>,
    mut __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_Set_Lambda_427<32>,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_1bc37(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_af47(
    mut __first: __wrap_iter<*mut f32>,
    mut __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_Set_Lambda_430<32>,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_02b50(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9095(
    mut __first: __wrap_iter<*mut f32>,
    mut __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_496<32>,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_fdfd6(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f790(
    mut __first: __wrap_iter<*mut f32>,
    mut __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_499<32>,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut f32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_f30ab(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2f06(
    mut __first: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    mut __last: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    __pred: *mut PersistentRegionBase_Iterate_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut unique_ptr_array_PersistentNode_256> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut unique_ptr_array_PersistentNode_256>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<unique_ptr_array_PersistentNode_256>(__first, __last) {
        if __invoke_Lambda_ref_637d(
            __pred,
            *__invoke___identity_ref::<*mut unique_ptr_array_PersistentNode_256>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut unique_ptr_array_PersistentNode_256>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9b0d(
    mut __first: __wrap_iter<*mut unique_ptr_CpuProfile>,
    mut __last: __wrap_iter<*mut unique_ptr_CpuProfile>,
    __pred: *mut CpuProfilesCollection_RemoveProfile_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut unique_ptr_CpuProfile> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut unique_ptr_CpuProfile>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<unique_ptr_CpuProfile>(__first, __last) {
        if __invoke_Lambda_ref_d9c3(
            __pred,
            *__invoke___identity_ref::<*mut unique_ptr_CpuProfile>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut unique_ptr_CpuProfile>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b29e(
    mut __first: __wrap_iter<*mut unique_ptr_HeapSnapshot>,
    mut __last: __wrap_iter<*mut unique_ptr_HeapSnapshot>,
    __pred: *mut HeapProfiler_RemoveSnapshot_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut unique_ptr_HeapSnapshot> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut unique_ptr_HeapSnapshot>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<unique_ptr_HeapSnapshot>(__first, __last) {
        if __invoke_Lambda_ref_7b1b(
            __pred,
            *__invoke___identity_ref::<*mut unique_ptr_HeapSnapshot>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut unique_ptr_HeapSnapshot>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_efbe(
    mut __first: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    mut __last: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    __pred: *mut CompilationStateImpl_TriggerCallbacks_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut unique_ptr_CompilationEventCallback> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut unique_ptr_CompilationEventCallback>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<unique_ptr_CompilationEventCallback>(__first, __last) {
        if __invoke_Lambda_ref_28ec(
            __pred,
            *__invoke___identity_ref::<*mut unique_ptr_CompilationEventCallback>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut unique_ptr_CompilationEventCallback>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b24b(
    mut __first: __wrap_iter<*mut u8>,
    mut __last: __wrap_iter<*mut u8>,
    __pred: *mut __all_of_7e2e_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut u8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut u8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<u8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa(
            __pred,
            *__invoke___identity_ref::<*mut u8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut u8>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_727b(
    mut __first: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    mut __last: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __pred: *mut AllocationCounter_InvokeAllocationObservers_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut AllocationCounter_AllocationObserverCounter> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut AllocationCounter_AllocationObserverCounter>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<AllocationCounter_AllocationObserverCounter>(__first, __last) {
        if __invoke_Lambda_ref_668d(
            __pred,
            __invoke___identity_ref::<*mut AllocationCounter_AllocationObserverCounter>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut AllocationCounter_AllocationObserverCounter>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_efad(
    mut __first: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    mut __last: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __pred: *mut AllocationCounter_RemoveAllocationObserver_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut AllocationCounter_AllocationObserverCounter> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut AllocationCounter_AllocationObserverCounter>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<AllocationCounter_AllocationObserverCounter>(__first, __last) {
        if __invoke_Lambda_ref_ef50(
            __pred,
            __invoke___identity_ref::<*mut AllocationCounter_AllocationObserverCounter>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut AllocationCounter_AllocationObserverCounter>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_095b(
    mut __first: __wrap_iter<*mut *mut Cluster>,
    mut __last: __wrap_iter<*mut *mut Cluster>,
    __pred: *mut BuiltinsSorter_SortClusters_Lambda_150,
    __proj: __identity,
) -> __wrap_iter<*mut *mut Cluster> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut Cluster>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut Cluster>(__first, __last) {
        if __invoke_Lambda_ref_Cluster_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut Cluster>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut Cluster>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_03b9(
    mut __first: __wrap_iter<*mut GCCallbacks_CallbackData>,
    mut __last: __wrap_iter<*mut GCCallbacks_CallbackData>,
    __pred: *mut GCCallbacks_FindCallback_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut GCCallbacks_CallbackData> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut GCCallbacks_CallbackData>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<GCCallbacks_CallbackData>(__first, __last) {
        if __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_24bd8(
            __pred,
            __invoke___identity_ref::<*mut GCCallbacks_CallbackData>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut GCCallbacks_CallbackData>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dc89(
    mut __first: __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData>,
    mut __last: __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData>,
    __pred: *mut GCCallbacksInSafepoint_FindCallback_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut GCCallbacksInSafepoint_CallbackData>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<GCCallbacksInSafepoint_CallbackData>(__first, __last) {
        if __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_1d328(
            __pred,
            __invoke___identity_ref::<*mut GCCallbacksInSafepoint_CallbackData>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut GCCallbacksInSafepoint_CallbackData>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_753e(
    mut __first: __wrap_iter<*mut *mut LargePage>,
    mut __last: __wrap_iter<*mut *mut LargePage>,
    __pred: *mut MemoryPool_LargePagePoolImpl_Add_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut LargePage> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut LargePage>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut LargePage>(__first, __last) {
        if __invoke_Lambda_ref_LargePage_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut LargePage>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut LargePage>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_888a(
    mut __first: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    mut __last: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    __pred: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryPool_PooledVirtualMemory>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryPool_PooledVirtualMemory>(__first, __last) {
        if __invoke_Lambda_ref_196c(
            __pred,
            __invoke___identity_ref::<*mut MemoryPool_PooledVirtualMemory>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryPool_PooledVirtualMemory>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4456(
    mut __first: __wrap_iter<*mut PooledPage>,
    mut __last: __wrap_iter<*mut PooledPage>,
    __pred: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut PooledPage> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut PooledPage>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<PooledPage>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_8c60c(
            __pred,
            __invoke___identity_ref::<*mut PooledPage>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8382(
    mut __first: __wrap_iter<*mut PooledPage>,
    mut __last: __wrap_iter<*mut PooledPage>,
    __pred: *mut MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut PooledPage> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut PooledPage>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<PooledPage>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_adf45(
            __pred,
            __invoke___identity_ref::<*mut PooledPage>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ea62(
    mut __first: __wrap_iter<*mut WeakScriptHandle>,
    mut __last: __wrap_iter<*mut WeakScriptHandle>,
    __pred: *mut WasmEngine_GetOrCreateScript_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut WeakScriptHandle> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut WeakScriptHandle>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<WeakScriptHandle>(__first, __last) {
        if __invoke_Lambda_ref_WeakScriptHandle_ref(
            __pred,
            __invoke___identity_ref::<*mut WeakScriptHandle>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut WeakScriptHandle>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a14a(
    mut __first: *mut pair<InstanceType, MapRef>,
    mut __last: *mut pair<InstanceType, MapRef>,
    __pred: *mut MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> *mut pair<InstanceType, MapRef> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut pair<InstanceType, MapRef>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_0967(
            __pred,
            *__invoke___identity_ref::<*mut pair<InstanceType, MapRef>>(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_927a(
    mut __first: *mut pair<String16, unique_ptr_DictionaryValue>,
    mut __last: *mut pair<String16, unique_ptr_DictionaryValue>,
    __pred: *mut __find_generic_288f_Lambda,
    __proj: __identity,
) -> *mut pair<String16, unique_ptr_DictionaryValue> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut pair<String16, unique_ptr_DictionaryValue>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_5ac0(
            __pred,
            __invoke___identity_ref::<*mut pair<String16, unique_ptr_DictionaryValue>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_pair_fn_void_ptr_ptr<T: Copy>(
    mut __first: *mut pair<Option<T>, *mut rt::c_void>,
    mut __last: *mut pair<Option<T>, *mut rt::c_void>,
    __pred: *mut __find_generic_Lambda<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>>,
    __proj: __identity,
) -> *mut pair<Option<T>, *mut rt::c_void> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut pair<Option<T>, *mut rt::c_void>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_pair_fn_void_ptr_ref_88::<T>(
            __pred,
            *__invoke___identity_ref::<*mut pair<Option<T>, *mut rt::c_void>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c495(
    mut __first: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    __last: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    __pred: *mut PreFinalizerHandler_InvokePreFinalizers_Lambda,
    __proj: *mut __identity,
) -> reverse_iterator<__wrap_iter<*mut PreFinalizer>> {
    while __Cr_op_ne_T_T_222_5f9c1::<PreFinalizer>(__first, __last) {
        if __invoke_Lambda_ref_PreFinalizer_ref(
            __pred,
            *__invoke___identity_ref::<*mut PreFinalizer>(*__proj, __first.__Cr_op_deref_const_390b9()),
        ) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut PreFinalizer>>::__Cr_op_inc_993af(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2711(
    mut __first: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __last: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __pred: *mut CpuProfilesCollection_StopProfiling_Lambda,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>> {
    while __Cr_op_ne_T_T_222_5f9c1::<unique_ptr_CpuProfile>(__first, __last) {
        if __invoke_Lambda_ref_b12e(
            __pred,
            *__invoke___identity_ref::<*mut unique_ptr_CpuProfile>(__proj, __first.__Cr_op_deref_const_390b9()),
        ) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut unique_ptr_CpuProfile>>::__Cr_op_inc_993af(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3d20(
    mut __first: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __last: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __pred: *mut CpuProfilesCollection_Lookup_Lambda,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>> {
    while __Cr_op_ne_T_T_222_5f9c1::<unique_ptr_CpuProfile>(__first, __last) {
        if __invoke_Lambda_ref_9be4(
            __pred,
            __invoke___identity_ref::<*mut unique_ptr_CpuProfile>(__proj, __first.__Cr_op_deref_const_390b9()),
        ) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut unique_ptr_CpuProfile>>::__Cr_op_inc_993af(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_143c(
    mut __first: *mut shared_ptr<BackingStore>,
    mut __last: *mut shared_ptr<BackingStore>,
    __pred: *mut __find_generic_715b_Lambda,
    __proj: __identity,
) -> *mut shared_ptr<BackingStore> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut shared_ptr<BackingStore>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_cee3(__pred, *__invoke___identity_ref::<*mut shared_ptr<BackingStore>>(__proj, __first))
        {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr<const N: usize>(
    mut __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __pred: *mut __find_generic_Lambda<*mut basic_string<i8>, [i8; N]>,
    __proj: __identity,
) -> *mut basic_string<i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_string_ref_88::<N>(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_6307(
    mut __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __pred: *mut __find_generic_string_ptr_acbf_Lambda,
    __proj: __identity,
) -> *mut basic_string<i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_string_ref(__pred, __invoke___identity_ref::<*mut basic_string<i8>>(__proj, __first)) {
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
    __pred: *mut __all_of_Lambda<*mut u32, SetupSimd256ImmediateInRegister_Lambda>,
    __proj: __identity,
) -> *mut u32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut u32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226>,
    __proj: __identity,
) -> *mut u32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut u32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231>,
    __proj: __identity,
) -> *mut u32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut u32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first),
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
    __pred: *mut __all_of_Lambda<*mut usize, logical_not_usize>,
    __proj: __identity,
) -> *mut usize {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut usize>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0(
            __pred,
            *__invoke___identity_ref::<*mut usize>(__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*mut usize, usize>,
    __proj: __identity,
) -> *mut usize {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut usize>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_usize_ref_88::<*mut usize>(
            __pred,
            *__invoke___identity_ref::<*mut usize>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_T_T_Lambda_ref___identity_ref_26_6657d<T: Copy>(
    mut __first: *mut Global<T>,
    mut __last: *mut Global<T>,
    __pred: *mut __find_generic_Lambda<*mut Global<T>, Local<T>>,
    __proj: __identity,
) -> *mut Global<T> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut Global<T>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_6bd59::<T>(__pred, __invoke___identity_ref::<*mut Global<T>>(__proj, __first))
        {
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_131bd(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_691ea(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_aa3c5(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_078d9(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_1e32e(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<ZoneCompactSet<MapRef>>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_09679::<ZoneCompactSet<MapRef>>(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_2c231<T: Copy>(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<
        ZoneCompactSet_MapRef_const_iterator,
        MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
    >,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_f2563::<T>(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_a1c0d<T: Copy>(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_bc237::<T>(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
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
    __pred: *mut __find_generic_Lambda<ZoneCompactSet_MapRef_const_iterator, MapRef>,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3 = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_ref_88_96cff::<ZoneCompactSet_MapRef_const_iterator>(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d89f(
    mut __first: *mut InstructionOperand,
    mut __last: *mut InstructionOperand,
    __pred: *mut __find_generic_Lambda<*mut InstructionOperand, InstructionOperand>,
    __proj: __identity,
) -> *mut InstructionOperand {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut InstructionOperand>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_8795(__pred, __invoke___identity_ref::<*mut InstructionOperand>(__proj, __first)) {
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
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut MapRef>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_78cc3(
            __pred,
            *__invoke___identity_ref::<*mut MapRef>(*__proj, __first),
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
    __pred: *mut __all_of_Lambda<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda>,
    __proj: __identity,
) -> Node_Uses_const_iterator {
    while __first.op_ne(__last) {
        if __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f(
            __pred,
            *__invoke___identity_ref::<*mut *mut Node>(__proj, &mut __first.op_deref()),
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
    __proj: __identity,
) -> *mut RpoNumber {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut RpoNumber>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_RpoNumber_ref(__pred, *__invoke___identity_ref::<*mut RpoNumber>(__proj, __first)) {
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
    __proj: __identity,
) -> *mut *mut SpillRange {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut SpillRange>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_SpillRange_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut SpillRange>(__proj, __first),
        ) {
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
    __proj: __identity,
) -> *mut UseInterval {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut UseInterval>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_c06a2(
            __pred,
            *__invoke___identity_ref::<*mut UseInterval>(__proj, __first),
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
    __proj: __identity,
) -> *mut UseInterval {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut UseInterval>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_b4d12(
            __pred,
            *__invoke___identity_ref::<*mut UseInterval>(__proj, __first),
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
    __proj: __identity,
) -> *mut *mut UsePosition {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut UsePosition>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_bce2f(
            __pred,
            *__invoke___identity_ref::<*mut *mut UsePosition>(__proj, __first),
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
    __proj: __identity,
) -> *const *mut UsePosition {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *mut UsePosition>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_795a5(
            __pred,
            *__invoke___identity_ref::<*const *mut UsePosition>(__proj, __first),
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
    __proj: __identity,
) -> *const *mut UsePosition {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *mut UsePosition>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_cbb94(
            __pred,
            *__invoke___identity_ref::<*const *mut UsePosition>(__proj, __first),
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
    __proj: __identity,
) -> *const *mut UsePosition {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *mut UsePosition>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_45d60(
            __pred,
            *__invoke___identity_ref::<*const *mut UsePosition>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__4f87d(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_23121,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_954bb(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__1589b(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_3092d,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_0fcfb(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__35abb(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_173ab(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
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
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__2304d(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_90421,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_ceeab(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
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
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__e5823(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_e35dd(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__52283(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9,
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_88_28347(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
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
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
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
    __proj: __identity,
) -> *mut EffectHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19(
            __pred,
            __invoke___identity_ref::<*mut EffectHandler>(__proj, __first),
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
    __proj: __identity,
) -> *mut SwitchOp_Case {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut SwitchOp_Case>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Case_ref(__pred, *__invoke___identity_ref::<*mut SwitchOp_Case>(__proj, __first)) {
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
    __proj: __identity,
) -> *mut MaglevLoopPeelInfo {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut MaglevLoopPeelInfo>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_1e95(__pred, __invoke___identity_ref::<*mut MaglevLoopPeelInfo>(__proj, __first)) {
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
    __proj: identity,
) -> *mut *mut ValueNode {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut ValueNode>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_ValueNode_ptr_ref(__pred, *__invoke_identity_ref::<*mut *mut ValueNode>(__proj, __first))
        {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr<T: Copy, U: Copy>(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_HasCatchAll_Lambda<T, U>,
    __proj: __identity,
) -> *mut CatchCase {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut CatchCase>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_CatchCase_ref_88::<T, U>(
            __pred,
            __invoke___identity_ref::<*mut CatchCase>(__proj, __first),
        ) {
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
    __pred: *mut __find_generic_Lambda<*mut String16, String16>,
    __proj: __identity,
) -> *mut String16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut String16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_String16_ref(__pred, __invoke___identity_ref::<*mut String16>(__proj, __first)) {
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
    __pred: *mut __find_generic_Lambda<
        *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    >,
    __proj: __identity,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_fn_ref(
            __pred,
            *__invoke___identity_ref::<*mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>(
                __proj, __first,
            ),
        ) {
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
    mut __pred: JsonParser_GetNextNonWhitespaceToken_Lambda<u8>,
) -> *const u8 {
    __find_if_const_u8_ptr_2a0e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e(
    __first: *const u8,
    __last: *const u8,
    mut __pred: JsonParser_ScanJsonPropertyKey_Lambda<u8>,
) -> *const u8 {
    __find_if_const_u8_ptr_8079(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5(
    __first: *const u16,
    __last: *const u16,
    mut __pred: JsonParser_GetNextNonWhitespaceToken_Lambda<u16>,
) -> *const u16 {
    __find_if_const_u16_ptr_0578(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1(
    __first: *const u16,
    __last: *const u16,
    mut __pred: JsonParser_ScanJsonPropertyKey_Lambda<u16>,
) -> *const u16 {
    __find_if_const_u16_ptr_97be(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_ba638(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    >,
) -> *const u16 {
    __find_if_const_u16_ptr_4f3a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_b91a4(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanString_Lambda_576,
        Scanner_ScanString_Lambda_580,
    >,
) -> *const u16 {
    __find_if_const_u16_ptr_a29e(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_0ffc3(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_392>,
) -> *const u16 {
    __find_if_const_u16_ptr_3e91(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9e6d5(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipSingleLineComment_Lambda>,
) -> *const u16 {
    __find_if_const_u16_ptr_fb32(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_d24c3(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipWhiteSpace_Lambda>,
) -> *const u16 {
    __find_if_const_u16_ptr_0e47(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9beeb(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_417>,
) -> *const u16 {
    __find_if_const_u16_ptr_4239(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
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
    __find_if_3935(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f4b9(
    __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    mut __pred: V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
) -> __deque_iterator_CachedScript_11ce {
    __find_if_bb14(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_i8_ptr_Lambda_ref(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: *mut NormalizePhaseName_Lambda_61,
) -> __wrap_iter<*mut i8> {
    __find_if_96dc(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_17ef(
    __first: __wrap_iter<*mut *mut BasePage>,
    __last: __wrap_iter<*mut *mut BasePage>,
    mut __pred: PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932,
) -> __wrap_iter<*mut *mut BasePage> {
    __find_if_3f5c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f6fc(
    __first: __wrap_iter_eba5,
    __last: __wrap_iter_eba5,
    __pred: *mut Isolate_CompactMicrotaskQueues_Lambda,
) -> __wrap_iter_eba5 {
    __find_if_d286(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__cbd28(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_Set_Lambda_427<64>,
) -> __wrap_iter<*mut f64> {
    __find_if_af63(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__bdb67(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_Set_Lambda_430<64>,
) -> __wrap_iter<*mut f64> {
    __find_if_b03b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__c240f(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_496<64>,
) -> __wrap_iter<*mut f64> {
    __find_if_947a(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__6517f(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_499<64>,
) -> __wrap_iter<*mut f64> {
    __find_if_37e8(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__98dff(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_Set_Lambda_427<32>,
) -> __wrap_iter<*mut f32> {
    __find_if_2178(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9de20(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_Set_Lambda_430<32>,
) -> __wrap_iter<*mut f32> {
    __find_if_af47(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__cc7a6(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_496<32>,
) -> __wrap_iter<*mut f32> {
    __find_if_9095(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__8925c(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: *mut FloatOperationTyper_ProductSet_Lambda_499<32>,
) -> __wrap_iter<*mut f32> {
    __find_if_f790(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_360a(
    __first: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    __last: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    __pred: *mut PersistentRegionBase_Iterate_Lambda,
) -> __wrap_iter<*mut unique_ptr_array_PersistentNode_256> {
    __find_if_2f06(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_123e(
    __first: __wrap_iter<*mut unique_ptr_CpuProfile>,
    __last: __wrap_iter<*mut unique_ptr_CpuProfile>,
    mut __pred: CpuProfilesCollection_RemoveProfile_Lambda,
) -> __wrap_iter<*mut unique_ptr_CpuProfile> {
    __find_if_9b0d(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_35e1(
    __first: __wrap_iter<*mut unique_ptr_HeapSnapshot>,
    __last: __wrap_iter<*mut unique_ptr_HeapSnapshot>,
    mut __pred: HeapProfiler_RemoveSnapshot_Lambda,
) -> __wrap_iter<*mut unique_ptr_HeapSnapshot> {
    __find_if_b29e(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_5ee7(
    __first: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    __last: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    __pred: *mut CompilationStateImpl_TriggerCallbacks_Lambda,
) -> __wrap_iter<*mut unique_ptr_CompilationEventCallback> {
    __find_if_efbe(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_d043(
    __first: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __last: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __pred: *mut AllocationCounter_InvokeAllocationObservers_Lambda,
) -> __wrap_iter<*mut AllocationCounter_AllocationObserverCounter> {
    __find_if_727b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_40c0(
    __first: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __last: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    mut __pred: AllocationCounter_RemoveAllocationObserver_Lambda,
) -> __wrap_iter<*mut AllocationCounter_AllocationObserverCounter> {
    __find_if_efad(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_1878(
    __first: __wrap_iter<*mut *mut Cluster>,
    __last: __wrap_iter<*mut *mut Cluster>,
    __pred: *mut BuiltinsSorter_SortClusters_Lambda_150,
) -> __wrap_iter<*mut *mut Cluster> {
    __find_if_095b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_84a5(
    __first: __wrap_iter<*mut GCCallbacks_CallbackData>,
    __last: __wrap_iter<*mut GCCallbacks_CallbackData>,
    mut __pred: GCCallbacks_FindCallback_Lambda,
) -> __wrap_iter<*mut GCCallbacks_CallbackData> {
    __find_if_03b9(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4326(
    __first: __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData>,
    __last: __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData>,
    mut __pred: GCCallbacksInSafepoint_FindCallback_Lambda,
) -> __wrap_iter<*mut GCCallbacksInSafepoint_CallbackData> {
    __find_if_dc89(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_6b5f(
    __first: __wrap_iter<*mut *mut LargePage>,
    __last: __wrap_iter<*mut *mut LargePage>,
    __pred: *mut MemoryPool_LargePagePoolImpl_Add_Lambda,
) -> __wrap_iter<*mut *mut LargePage> {
    __find_if_753e(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_7bac(
    __first: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    __last: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    __pred: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory>,
) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
    __find_if_888a(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_2c6a(
    __first: __wrap_iter<*mut PooledPage>,
    __last: __wrap_iter<*mut PooledPage>,
    __pred: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage>,
) -> __wrap_iter<*mut PooledPage> {
    __find_if_4456(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_22d1(
    __first: __wrap_iter<*mut PooledPage>,
    __last: __wrap_iter<*mut PooledPage>,
    __pred: *mut MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
) -> __wrap_iter<*mut PooledPage> {
    __find_if_8382(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_af9a(
    __first: __wrap_iter<*mut WeakScriptHandle>,
    __last: __wrap_iter<*mut WeakScriptHandle>,
    __pred: *mut WasmEngine_GetOrCreateScript_Lambda,
) -> __wrap_iter<*mut WeakScriptHandle> {
    __find_if_ea62(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_c7c4(
    __first: *mut pair<InstanceType, MapRef>,
    __last: *mut pair<InstanceType, MapRef>,
    mut __pred: MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
) -> *mut pair<InstanceType, MapRef> {
    __find_if_a14a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_1a40(
    __first: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    __last: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    __pred: *mut PreFinalizerHandler_InvokePreFinalizers_Lambda,
) -> reverse_iterator<__wrap_iter<*mut PreFinalizer>> {
    __find_if_c495(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_043f(
    __first: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __last: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    mut __pred: CpuProfilesCollection_StopProfiling_Lambda,
) -> reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>> {
    __find_if_2711(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4f8f(
    __first: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    __last: reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>>,
    mut __pred: CpuProfilesCollection_Lookup_Lambda,
) -> reverse_iterator<__wrap_iter<*mut unique_ptr_CpuProfile>> {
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
    __find_if_7e30(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_9dc42(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    mut __pred: LiveRange_NextEndAfter_Lambda,
) -> *mut UseInterval {
    __find_if_UseInterval_ptr_f0e0(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_81a60(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    mut __pred: LiveRange_NextStartAfter_Lambda,
) -> *mut UseInterval {
    __find_if_UseInterval_ptr_761c(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_UsePosition_ptr_ptr_Lambda(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    mut __pred: TopLevelLiveRange_AddUsePosition_Lambda,
) -> *mut *mut UsePosition {
    __find_if_c171(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__ca2dd(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextUsePositionRegisterIsBeneficial_Lambda,
) -> *const *mut UsePosition {
    __find_if_34b5(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__85ca4(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextUsePositionSpillDetrimental_Lambda,
) -> *const *mut UsePosition {
    __find_if_538c(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__32a74(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextRegisterPosition_Lambda,
) -> *const *mut UsePosition {
    __find_if_1e11(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_7b90d(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_23121,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__4f87d(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_c9957(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_3092d,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__1589b(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_12fd3(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__35abb(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_0bb07(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_9766(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_6b6a3(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_90421,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__2304d(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_be91b(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_88e9(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_b245d(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__e5823(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_c6f87(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9,
) -> *mut EffectHandler {
    __Cr___find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_ref__52283(
        __first,
        __last,
        &raw mut __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_c52dc(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_728f_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_a5ff(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_f8f7e(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_c4f8(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_Case_ptr_Lambda(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    mut __pred: IsUnlikelySuccessor_Lambda,
) -> *mut SwitchOp_Case {
    __find_if_Case_ptr_c481(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_MaglevLoopPeelInfo_ptr_Lambda(
    __first: *mut MaglevLoopPeelInfo,
    __last: *mut MaglevLoopPeelInfo,
    mut __pred: MaglevLoopPeeler_ResolveLoopHeader_Lambda,
) -> *mut MaglevLoopPeelInfo {
    __find_if_f33e(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}
