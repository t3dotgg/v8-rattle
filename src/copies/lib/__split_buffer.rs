// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore};
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorSession_Inspectable, V8StackFrame, V8StackTraceId};
use crate::include::v8_local_handle::{Local, LocalUnchecked};
use crate::include::v8_message::Message;
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Task;
use crate::include::v8_primitive::{Name, String_};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
use crate::include::v8_script::{Module, ScriptCompiler_FlexibleExternalSourceStream_Chunk};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    allocator, allocator_1ee2, allocator_772a, allocator_Local, allocator_TaggedImpl_1_usize,
    allocator_pair_VariableProxy_ptr_i32, allocator_pair_i32_String16, allocator_pair_usize_const_i8_ptr,
    allocator_ssub_match,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_allocator_Handle_Object, allocator_traits_allocator_LocalUnchecked_Value,
    allocator_traits_allocator_NameMap, allocator_traits_allocator_UniqueArray_i8,
    allocator_traits_allocator_csub_match, allocator_traits_allocator_string,
    allocator_traits_allocator_weak_ptr_NativeModule,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056,
    __Cr_unique_ptr_Task_abff1, unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector,
    unique_ptr_BreakLocation, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_DebugSymbols,
    unique_ptr_DelayedEventBase, unique_ptr_DictionaryValue, unique_ptr_EntryPreview, unique_ptr_Evacuator,
    unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_InternalPropertyDescriptor,
    unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_Node, unique_ptr_ParallelItem,
    unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode,
    unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256, unique_ptr_i8_array,
};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_1b0b7, __Cr___split_buffer_70ae5,
    __Cr___split_buffer_pointer_layout_dd893, __Cr___split_buffer_size_layout_1e79_01e79,
    __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422, __Cr___split_buffer_size_layout_4213_b4213,
    __Cr___split_buffer_size_layout_bd5b_0bd5b, __Cr___split_buffer_size_layout_e9f3f,
    __split_buffer_04c9__ConstructTransaction, __split_buffer_0893__ConstructTransaction,
    __split_buffer_0ffc__ConstructTransaction, __split_buffer_100a__ConstructTransaction,
    __split_buffer_118e__ConstructTransaction, __split_buffer_1a8e__ConstructTransaction,
    __split_buffer_1b45__ConstructTransaction, __split_buffer_1bda, __split_buffer_203a__ConstructTransaction,
    __split_buffer_219a__ConstructTransaction, __split_buffer_2638__ConstructTransaction,
    __split_buffer_26db__ConstructTransaction, __split_buffer_27a8__ConstructTransaction, __split_buffer_3058,
    __split_buffer_3058__ConstructTransaction, __split_buffer_3247, __split_buffer_3618__ConstructTransaction,
    __split_buffer_3d08__ConstructTransaction, __split_buffer_42a7, __split_buffer_46fe,
    __split_buffer_46fe__ConstructTransaction, __split_buffer_47f9__ConstructTransaction,
    __split_buffer_49cb__ConstructTransaction, __split_buffer_4b14__ConstructTransaction, __split_buffer_4b9f,
    __split_buffer_4b9f__ConstructTransaction, __split_buffer_4cba, __split_buffer_4cee__ConstructTransaction,
    __split_buffer_52f6__ConstructTransaction, __split_buffer_5486, __split_buffer_5e05__ConstructTransaction,
    __split_buffer_60c3__ConstructTransaction, __split_buffer_6139__ConstructTransaction,
    __split_buffer_6380__ConstructTransaction, __split_buffer_64ef__ConstructTransaction, __split_buffer_6c13,
    __split_buffer_6c13__ConstructTransaction, __split_buffer_7559__ConstructTransaction, __split_buffer_7e35,
    __split_buffer_7f05__ConstructTransaction, __split_buffer_8363__ConstructTransaction,
    __split_buffer_96f6__ConstructTransaction, __split_buffer_977a__ConstructTransaction,
    __split_buffer_9c99__ConstructTransaction, __split_buffer_9d88, __split_buffer_9d88__ConstructTransaction,
    __split_buffer_AddressRegion_461d__ConstructTransaction, __split_buffer_BasePage_ptr_29e2__ConstructTransaction,
    __split_buffer_CachedScript_ptr_eda2__ConstructTransaction,
    __split_buffer_CoverageBlock_2cad__ConstructTransaction, __split_buffer_Declaration_0ba8,
    __split_buffer_DisassemblyChunk_2e23__ConstructTransaction,
    __split_buffer_Handle_Object_ae8b__ConstructTransaction, __split_buffer_HeapEntry_ptr_dcd5__ConstructTransaction,
    __split_buffer_JSDispatchHandle_885b, __split_buffer_JSDispatchHandle_885b__ConstructTransaction,
    __split_buffer_JsType_b5a1__ConstructTransaction, __split_buffer_Local_fcd1,
    __split_buffer_NameMap_f284__ConstructTransaction, __split_buffer_NodeState_ptr_145e__ConstructTransaction,
    __split_buffer_NodeState_ptr_5ec3__ConstructTransaction, __split_buffer_NodeState_ptr_ddc8__ConstructTransaction,
    __split_buffer_Node_ptr_b42b__ConstructTransaction, __split_buffer_Node_ptr_bb01__ConstructTransaction,
    __split_buffer_Node_ptr_ptr_0258__ConstructTransaction, __split_buffer_Node_ptr_ptr_ac34__ConstructTransaction,
    __split_buffer_ObjectStatsEntry_210a__ConstructTransaction, __split_buffer_OpIndex_ptr_6958__ConstructTransaction,
    __split_buffer_PooledPage_0b7f__ConstructTransaction, __split_buffer_RpoNumber_ptr_736d__ConstructTransaction,
    __split_buffer_SampleInfo_ptr_bb7d__ConstructTransaction, __split_buffer_Segment_3544, __split_buffer_Segment_9092,
    __split_buffer_Segment_9d24, __split_buffer_Segment_9e3d,
    __split_buffer_SnapshotData_ptr_0346__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_0cc3__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_2f62__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_4044__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_5413__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_601f__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_63be__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_a8cb__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_b219__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_b84f__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_f82f__ConstructTransaction, __split_buffer_StackEntry_aaf7,
    __split_buffer_State_ptr_3c27__ConstructTransaction, __split_buffer_State_ptr_be46__ConstructTransaction,
    __split_buffer_TypeDefinition_cd49__ConstructTransaction, __split_buffer_UniqueArray_i8_63a7__ConstructTransaction,
    __split_buffer_ValueType_8885__ConstructTransaction, __split_buffer_Value_69ee__ConstructTransaction,
    __split_buffer_WasmCode_ptr_3a7c__ConstructTransaction, __split_buffer_WasmFunction_e879__ConstructTransaction,
    __split_buffer_WasmMemory_09d6__ConstructTransaction, __split_buffer_WireBytesRef_dde2__ConstructTransaction,
    __split_buffer___state_i8_ptr_c319__ConstructTransaction, __split_buffer_a552,
    __split_buffer_a9cb__ConstructTransaction, __split_buffer_abb0, __split_buffer_b6f7__ConstructTransaction,
    __split_buffer_bb1b__ConstructTransaction, __split_buffer_bd57, __split_buffer_be6a, __split_buffer_c23f,
    __split_buffer_c23f__ConstructTransaction, __split_buffer_c7a8__ConstructTransaction,
    __split_buffer_cb75__ConstructTransaction, __split_buffer_cbba__ConstructTransaction,
    __split_buffer_cff2__ConstructTransaction, __split_buffer_csub_match_1106__ConstructTransaction,
    __split_buffer_d258__ConstructTransaction, __split_buffer_d53f__ConstructTransaction,
    __split_buffer_db35__ConstructTransaction, __split_buffer_deef, __split_buffer_e2b7__ConstructTransaction,
    __split_buffer_e572__ConstructTransaction, __split_buffer_e577__ConstructTransaction,
    __split_buffer_e5a7__ConstructTransaction, __split_buffer_e6cb__ConstructTransaction,
    __split_buffer_e74c__ConstructTransaction, __split_buffer_e853__ConstructTransaction, __split_buffer_eb1c,
    __split_buffer_f156__ConstructTransaction, __split_buffer_f2d4__ConstructTransaction,
    __split_buffer_f7d2__ConstructTransaction, __split_buffer_f9c1__ConstructTransaction,
    __split_buffer_fc4a__ConstructTransaction, __split_buffer_fdea__ConstructTransaction,
    __split_buffer_i32_263d__ConstructTransaction, __split_buffer_i32_ptr_1938__ConstructTransaction,
    __split_buffer_i32_ptr_8d4e__ConstructTransaction, __split_buffer_iterator_44e1__ConstructTransaction,
    __split_buffer_pair_i32_i32_c30a, __split_buffer_pair_i32_usize_e340, __split_buffer_pair_i8_i8_2acf,
    __split_buffer_pair_u32_u32_7662, __split_buffer_pair_u32_u8_cbd1, __split_buffer_pair_usize_u32_714f,
    __split_buffer_pair_usize_usize_1f82, __split_buffer_size_layout_0247, __split_buffer_size_layout_036c,
    __split_buffer_size_layout_04bf, __split_buffer_size_layout_04cf, __split_buffer_size_layout_0763,
    __split_buffer_size_layout_0989, __split_buffer_size_layout_0bd5, __split_buffer_size_layout_0c6d,
    __split_buffer_size_layout_0e92, __split_buffer_size_layout_125b, __split_buffer_size_layout_1509,
    __split_buffer_size_layout_1c9b, __split_buffer_size_layout_1d4a, __split_buffer_size_layout_1ecf,
    __split_buffer_size_layout_1f4c, __split_buffer_size_layout_1fb6, __split_buffer_size_layout_20a4,
    __split_buffer_size_layout_24d9, __split_buffer_size_layout_2557, __split_buffer_size_layout_289c,
    __split_buffer_size_layout_28b0, __split_buffer_size_layout_2a19, __split_buffer_size_layout_2cb1,
    __split_buffer_size_layout_2e5a, __split_buffer_size_layout_2e8a, __split_buffer_size_layout_2eb9,
    __split_buffer_size_layout_309d, __split_buffer_size_layout_3238, __split_buffer_size_layout_3279,
    __split_buffer_size_layout_33ce, __split_buffer_size_layout_33f1, __split_buffer_size_layout_3411,
    __split_buffer_size_layout_344a, __split_buffer_size_layout_366c, __split_buffer_size_layout_3769,
    __split_buffer_size_layout_3871, __split_buffer_size_layout_3a54, __split_buffer_size_layout_3d76,
    __split_buffer_size_layout_3df8, __split_buffer_size_layout_3e0c, __split_buffer_size_layout_3e67,
    __split_buffer_size_layout_3e7f, __split_buffer_size_layout_409a, __split_buffer_size_layout_40af,
    __split_buffer_size_layout_4203, __split_buffer_size_layout_4428, __split_buffer_size_layout_452b,
    __split_buffer_size_layout_4c94, __split_buffer_size_layout_4d16, __split_buffer_size_layout_53b2,
    __split_buffer_size_layout_54b1, __split_buffer_size_layout_5af1, __split_buffer_size_layout_5b47,
    __split_buffer_size_layout_5e40, __split_buffer_size_layout_5ee9, __split_buffer_size_layout_618e,
    __split_buffer_size_layout_68b8, __split_buffer_size_layout_6951, __split_buffer_size_layout_708d,
    __split_buffer_size_layout_7091, __split_buffer_size_layout_718b, __split_buffer_size_layout_794f,
    __split_buffer_size_layout_795c, __split_buffer_size_layout_7df4, __split_buffer_size_layout_7eaf,
    __split_buffer_size_layout_8050, __split_buffer_size_layout_809e, __split_buffer_size_layout_8244,
    __split_buffer_size_layout_8435, __split_buffer_size_layout_8be5, __split_buffer_size_layout_8d36,
    __split_buffer_size_layout_8d53, __split_buffer_size_layout_8dd8, __split_buffer_size_layout_9159,
    __split_buffer_size_layout_956d, __split_buffer_size_layout_9778, __split_buffer_size_layout_9810,
    __split_buffer_size_layout_9903, __split_buffer_size_layout_99f0, __split_buffer_size_layout_9a64,
    __split_buffer_size_layout_9c90, __split_buffer_size_layout_9ef1, __split_buffer_size_layout_a1db,
    __split_buffer_size_layout_a57d, __split_buffer_size_layout_a6a0, __split_buffer_size_layout_a7ff,
    __split_buffer_size_layout_ab6d, __split_buffer_size_layout_afac, __split_buffer_size_layout_b18d,
    __split_buffer_size_layout_b226, __split_buffer_size_layout_b34e, __split_buffer_size_layout_b5d0,
    __split_buffer_size_layout_bc26, __split_buffer_size_layout_bfaa, __split_buffer_size_layout_c8dc,
    __split_buffer_size_layout_c992, __split_buffer_size_layout_c993, __split_buffer_size_layout_cd1d,
    __split_buffer_size_layout_cd2b, __split_buffer_size_layout_ce4a, __split_buffer_size_layout_d05c,
    __split_buffer_size_layout_dae2, __split_buffer_size_layout_ddd7, __split_buffer_size_layout_e0aa,
    __split_buffer_size_layout_e33e, __split_buffer_size_layout_e3e8, __split_buffer_size_layout_e44f,
    __split_buffer_size_layout_e476, __split_buffer_size_layout_e634, __split_buffer_size_layout_e656,
    __split_buffer_size_layout_f3c9, __split_buffer_size_layout_f466, __split_buffer_size_layout_f651,
    __split_buffer_size_layout_f65f, __split_buffer_size_layout_f6fb, __split_buffer_size_layout_f7dc,
    __split_buffer_size_layout_fb77, __split_buffer_size_layout_fbce, __split_buffer_size_layout_fdc1,
    __split_buffer_size_layout_fe78, __split_buffer_span_const_i8_c8cd, __split_buffer_ssub_match_35cc,
    __split_buffer_ssub_match_35cc__ConstructTransaction, __split_buffer_string_a8b6__ConstructTransaction,
    __split_buffer_string_view_d355, __split_buffer_u16_2842__ConstructTransaction,
    __split_buffer_u32_a8d9__ConstructTransaction, __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction,
    __split_buffer_usize_ptr_67df__ConstructTransaction, __split_buffer_void_ptr_74c1__ConstructTransaction,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e, pair, pair_1640, pair_41d9,
    pair_9527, pair_Global_Context_const_i8_ptr, pair_Handle_Object_Handle_Object, pair_JSDispatchHandle_u16,
    pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa, pair_Tagged_String__i32, pair_a11d, pair_const_string_f64,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
    pair_u32_CallTargetVector,
};
use crate::lib::__vector::vector::{vector_DeserializationUnit, vector_JsType, vector_Part, vector_ValueType};
use crate::lib::regex::{__state_i8, sub_match};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_u32_u32_u32};
use crate::lib::unordered_map::unordered_map_9342;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::move_::{move__18ce, move__3fea, move__bc55};
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_e402;
use crate::src::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_0414, __uninitialized_allocator_relocate_1047,
    __uninitialized_allocator_relocate_15cb, __uninitialized_allocator_relocate_1fd3,
    __uninitialized_allocator_relocate_23ab, __uninitialized_allocator_relocate_24ff,
    __uninitialized_allocator_relocate_3144, __uninitialized_allocator_relocate_33a8,
    __uninitialized_allocator_relocate_414a, __uninitialized_allocator_relocate_45c2,
    __uninitialized_allocator_relocate_4e58, __uninitialized_allocator_relocate_5173,
    __uninitialized_allocator_relocate_55a6, __uninitialized_allocator_relocate_5842,
    __uninitialized_allocator_relocate_7627, __uninitialized_allocator_relocate_785f,
    __uninitialized_allocator_relocate_7f3b, __uninitialized_allocator_relocate_80a5,
    __uninitialized_allocator_relocate_87f4, __uninitialized_allocator_relocate_8967,
    __uninitialized_allocator_relocate_8e02, __uninitialized_allocator_relocate_8e3f,
    __uninitialized_allocator_relocate_92f2, __uninitialized_allocator_relocate_a35c,
    __uninitialized_allocator_relocate_a3c3, __uninitialized_allocator_relocate_a3e8,
    __uninitialized_allocator_relocate_ad76, __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_Local_Local_ptr,
    __uninitialized_allocator_relocate_allocator_Locale_Locale_ptr,
    __uninitialized_allocator_relocate_allocator_NameMap_NameMap_ptr,
    __uninitialized_allocator_relocate_allocator_Part_Part_ptr,
    __uninitialized_allocator_relocate_allocator_String16_String16_ptr, __uninitialized_allocator_relocate_bc23,
    __uninitialized_allocator_relocate_c4ef, __uninitialized_allocator_relocate_c868,
    __uninitialized_allocator_relocate_cc64, __uninitialized_allocator_relocate_d110,
    __uninitialized_allocator_relocate_d6a2, __uninitialized_allocator_relocate_d750,
    __uninitialized_allocator_relocate_d770, __uninitialized_allocator_relocate_dbfa,
    __uninitialized_allocator_relocate_dcd5, __uninitialized_allocator_relocate_df02,
    __uninitialized_allocator_relocate_e7f2, __uninitialized_allocator_relocate_ef46,
    __uninitialized_allocator_relocate_f69a, __uninitialized_allocator_relocate_f73c,
};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::debug_interface::{Script, WasmScript_DebugSymbols};
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState_SweptPageState};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocator_usize};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mark_compact::{MigrationObserver, ParallelItem};
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist_MarkingItem;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry, ReadOnlyPage,
};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::heap::slot_set::TypedSlots_TypedSlot;
use crate::src::heap::sweeper::{Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyChunk, V8DebuggerAgentImpl_CachedScript};
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::JsonParser_JsonContinuation;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
use crate::src::parsing::preparser::PreParser;
use crate::src::parsing::scanner_character_streams::{ChunkedStream_Chunk, Utf8ExternalStreamingStream_Chunk};
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTracker_FunctionInfo};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl_Edge, EntrySourceLocation, HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo,
    HeapObjectsMap_TimeInterval, SourceScopeInfo, SourceScopeUse,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CpuProfile_SampleInfo, Position, ProfileNode,
    SourcePositionTable_SourcePositionTuple,
};
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
use crate::src::runtime::runtime_object::PrivateMember;
use crate::src::sandbox::external_pointer_table::SegmentsIterator_Segment_CompactionResult_Stream;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::deserializer::Deserializer_UnresolvedForwardRef;
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    AdaptiveMap, CallTarget, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal,
    WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_objects::{WasmModuleObject, WasmTagObject};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
use crate::third_party::inspector_protocol::crdtp::json::State;

impl __Cr___split_buffer_pointer_layout_dd893<*mut pair_Tagged_String__i32> {
    #[inline]
    pub unsafe fn __reset(this: *mut Self) {
        (*this).__front_cap_ = std::ptr::null_mut::<*mut pair_Tagged_String__i32>();
        (*this).__begin_ = std::ptr::null_mut::<*mut pair_Tagged_String__i32>();
        (*this).__end_ = std::ptr::null_mut::<*mut pair_Tagged_String__i32>();
        (*this).__back_cap_ = std::ptr::null_mut::<*mut pair_Tagged_String__i32>();
    }
}

impl __split_buffer_size_layout_7df4 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_StackTraceDebugDetails_ptr_ref(
        this: *mut Self,
        __first: *mut *mut StackTraceDebugDetails,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0414(
            &raw mut (*this).__front_cap_ as *mut allocator<StackTraceDebugDetails>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3d76 {
    #[inline]
    pub unsafe fn __relocate_PageStatistics_ptr_ref(
        this: *mut Self,
        __first: *mut *mut HeapStatistics_PageStatistics,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7627(
            &raw mut (*this).__front_cap_ as *mut allocator<HeapStatistics_PageStatistics>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0e92 {
    #[inline]
    pub unsafe fn __relocate_SpaceStatistics_ptr_ref(
        this: *mut Self,
        __first: *mut *mut HeapStatistics_SpaceStatistics,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d750(
            &raw mut (*this).__front_cap_ as *mut allocator<HeapStatistics_SpaceStatistics>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_33ce {
    #[inline]
    pub unsafe fn __relocate_SweptPageState_ptr_ref(
        this: *mut Self,
        __first: *mut *mut SweepingState_SweptPageState,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_15cb(
            &raw mut (*this).__front_cap_ as *mut allocator<SweepingState_SweptPageState>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2cb1 {
    #[inline]
    pub unsafe fn __relocate_BasicPersistent_MicrotaskQueue_1c92_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_55a6(
            &raw mut (*this).__front_cap_ as *mut allocator_1ee2,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e476 {
    #[inline]
    pub unsafe fn __relocate_Local_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Worklist_Local<Tagged_HeapObject, 64>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Local_Local_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator_Local,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e656 {
    #[inline]
    pub unsafe fn __relocate_Locale_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Locale,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Locale_Locale_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Locale>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4c94 {
    #[inline]
    pub unsafe fn __relocate_UnicodeString_ptr_ref(
        this: *mut Self,
        __first: *mut *mut UnicodeString,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8e02(
            &raw mut (*this).__front_cap_ as *mut allocator<UnicodeString>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f6fb {
    #[inline]
    pub unsafe fn __relocate___state_i8_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __state_i8,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_87f4(
            &raw mut (*this).__front_cap_ as *mut allocator<__state_i8>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9778 {
    #[inline]
    pub unsafe fn __relocate_pair_i32_String16_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair<i32, String16>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_df02(
            &raw mut (*this).__front_cap_ as *mut allocator_pair_i32_String16,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ddd7 {
    #[inline]
    pub unsafe fn __relocate_pair_u32_CallTargetVector_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair_u32_CallTargetVector,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cc64(
            &raw mut (*this).__front_cap_ as *mut allocator<pair_u32_CallTargetVector>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cd2b {
    #[inline]
    pub unsafe fn __relocate_pair_Global_Context_const_i8_ptr_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair_Global_Context_const_i8_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d770(
            &raw mut (*this).__front_cap_ as *mut allocator<pair_Global_Context_const_i8_ptr>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4203 {
    #[inline]
    pub unsafe fn __relocate_pair_String16_5977_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair<String16, unique_ptr_DictionaryValue>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ad76(
            &raw mut (*this).__front_cap_ as *mut allocator_772a,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0989 {
    #[inline]
    pub unsafe fn __relocate_unordered_map_9342_ptr_ref(
        this: *mut Self,
        __first: *mut *mut unordered_map_9342,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a3c3(
            &raw mut (*this).__front_cap_ as *mut allocator<unordered_map_9342>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f651 {
    #[inline]
    pub unsafe fn __relocate_CompiledWasmModule_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CompiledWasmModule,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5173(
            &raw mut (*this).__front_cap_ as *mut allocator<CompiledWasmModule>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2e5a {
    #[inline]
    pub unsafe fn __relocate_CpuProfileDeoptInfo_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CpuProfileDeoptInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_dbfa(
            &raw mut (*this).__front_cap_ as *mut allocator<CpuProfileDeoptInfo>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9a64 {
    #[inline]
    pub unsafe fn __relocate_UniqueArray_i8_ptr_ref(
        this: *mut Self,
        __first: *mut *mut UniqueArray<i8>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a3e8(
            &raw mut (*this).__front_cap_ as *mut allocator<UniqueArray<i8>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __Cr___split_buffer_size_layout_bd5b_0bd5b {
    #[inline]
    pub unsafe fn __relocate_Part_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Part,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Part_Part_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Part>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4d16 {
    #[inline]
    pub unsafe fn __relocate_PatternData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PatternData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ef46(
            &raw mut (*this).__front_cap_ as *mut allocator<PatternData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a7ff {
    #[inline]
    pub unsafe fn __relocate_PatternItem_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PatternItem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f69a(
            &raw mut (*this).__front_cap_ as *mut allocator<PatternItem>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_afac {
    #[inline]
    pub unsafe fn __relocate_CodeCommentEntry_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CodeCommentEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_80a5(
            &raw mut (*this).__front_cap_ as *mut allocator<CodeCommentEntry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_809e {
    #[inline]
    pub unsafe fn __relocate_ContextWorklistPair_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ContextWorklistPair,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d110(
            &raw mut (*this).__front_cap_ as *mut allocator<ContextWorklistPair>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1c9b {
    #[inline]
    pub unsafe fn __relocate_CoverageFunction_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CoverageFunction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_92f2(
            &raw mut (*this).__front_cap_ as *mut allocator<CoverageFunction>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9810 {
    #[inline]
    pub unsafe fn __relocate_CoverageScript_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CoverageScript,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5842(
            &raw mut (*this).__front_cap_ as *mut allocator<CoverageScript>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3e7f {
    #[inline]
    pub unsafe fn __relocate_ContextChainElement_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DebugEvaluate_ContextBuilder_ContextChainElement,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_dcd5(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a6a0 {
    #[inline]
    pub unsafe fn __relocate_DeferredFinalizationJobData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DeferredFinalizationJobData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c4ef(
            &raw mut (*this).__front_cap_ as *mut allocator<DeferredFinalizationJobData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0763 {
    #[inline]
    pub unsafe fn __relocate_PooledVirtualMemory_ptr_ref(
        this: *mut Self,
        __first: *mut *mut MemoryPool_PooledVirtualMemory,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_414a(
            &raw mut (*this).__front_cap_ as *mut allocator<MemoryPool_PooledVirtualMemory>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_PooledVirtualMemory_ptr(
        this: *mut Self,
        __pivot: *mut MemoryPool_PooledVirtualMemory,
        __first: *mut *mut MemoryPool_PooledVirtualMemory,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_414a(
            &raw mut (*this).__front_cap_ as *mut allocator<MemoryPool_PooledVirtualMemory>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_414a(
            &raw mut (*this).__front_cap_ as *mut allocator<MemoryPool_PooledVirtualMemory>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_289c {
    #[inline]
    pub unsafe fn __relocate_PerClientSafepointData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PerClientSafepointData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8e3f(
            &raw mut (*this).__front_cap_ as *mut allocator<PerClientSafepointData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3a54 {
    #[inline]
    pub unsafe fn __relocate_PooledPage_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PooledPage,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_33a8(
            &raw mut (*this).__front_cap_ as *mut allocator<PooledPage>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_PooledPage_ptr(
        this: *mut Self,
        __pivot: *mut PooledPage,
        __first: *mut *mut PooledPage,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut PooledPage {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_33a8(
            &raw mut (*this).__front_cap_ as *mut allocator<PooledPage>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_33a8(
            &raw mut (*this).__front_cap_ as *mut allocator<PooledPage>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_e3e8 {
    #[inline]
    pub unsafe fn __Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_735b7(
        this: *mut Self,
        __first: *mut *mut Utf8ExternalStreamingStream_Chunk,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Utf8ExternalStreamingStream_Chunk>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_125b {
    #[inline]
    pub unsafe fn __relocate_VirtualMemory_ptr_ref(
        this: *mut Self,
        __first: *mut *mut VirtualMemory,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1fd3(
            &raw mut (*this).__front_cap_ as *mut allocator<VirtualMemory>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_53b2 {
    #[inline]
    pub unsafe fn __relocate_LoopUsedNodes_ptr_ref(
        this: *mut Self,
        __first: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d6a2(
            &raw mut (*this).__front_cap_ as *mut allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3df8 {
    #[inline]
    pub unsafe fn __relocate_EntryBuilder_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DebugSideTableBuilder_EntryBuilder,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f73c(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugSideTableBuilder_EntryBuilder>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b226 {
    #[inline]
    pub unsafe fn __relocate_WeakScriptHandle_ptr_ref(
        this: *mut Self,
        __first: *mut *mut WeakScriptHandle,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_785f(
            &raw mut (*this).__front_cap_ as *mut allocator<WeakScriptHandle>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9ef1 {
    #[inline]
    pub unsafe fn __relocate_NameMap_ptr_ref(
        this: *mut Self,
        __first: *mut *mut AdaptiveMap<WireBytesRef>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_NameMap_NameMap_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<AdaptiveMap<WireBytesRef>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_04bf {
    #[inline]
    pub unsafe fn __Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_a8aa3(
        this: *mut Self,
        __first: *mut *mut DebugSideTable_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugSideTable_Entry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5ee9 {
    #[inline]
    pub unsafe fn __relocate_DeserializationUnit_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DeserializationUnit,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4e58(
            &raw mut (*this).__front_cap_ as *mut allocator<DeserializationUnit>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_DeserializationUnit_ptr(
        this: *mut Self,
        __pivot: *mut DeserializationUnit,
        __first: *mut *mut DeserializationUnit,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut DeserializationUnit {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_4e58(
            &raw mut (*this).__front_cap_ as *mut allocator<DeserializationUnit>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_4e58(
            &raw mut (*this).__front_cap_ as *mut allocator<DeserializationUnit>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_3769 {
    #[inline]
    pub unsafe fn __relocate_UnpublishedWasmCode_ptr_ref(
        this: *mut Self,
        __first: *mut *mut UnpublishedWasmCode,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_45c2(
            &raw mut (*this).__front_cap_ as *mut allocator<UnpublishedWasmCode>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_UnpublishedWasmCode_ptr(
        this: *mut Self,
        __pivot: *mut UnpublishedWasmCode,
        __first: *mut *mut UnpublishedWasmCode,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut UnpublishedWasmCode {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_45c2(
            &raw mut (*this).__front_cap_ as *mut allocator<UnpublishedWasmCode>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_45c2(
            &raw mut (*this).__front_cap_ as *mut allocator<UnpublishedWasmCode>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_04cf {
    #[inline]
    pub unsafe fn __relocate_WasmCompilationResult_ptr_ref(
        this: *mut Self,
        __first: *mut *mut WasmCompilationResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a35c(
            &raw mut (*this).__front_cap_ as *mut allocator<WasmCompilationResult>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_bfaa {
    #[inline]
    pub unsafe fn __relocate_ExportData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ExportData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_24ff(
            &raw mut (*this).__front_cap_ as *mut allocator<ExportData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_99f0 {
    #[inline]
    pub unsafe fn __relocate_DelayedEntry_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DefaultForegroundTaskRunner_DelayedEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c868(
            &raw mut (*this).__front_cap_ as *mut allocator<DefaultForegroundTaskRunner_DelayedEntry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8d36 {
    #[inline]
    pub unsafe fn __relocate_EntryMirror_ptr_ref(
        this: *mut Self,
        __first: *mut *mut EntryMirror,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7f3b(
            &raw mut (*this).__front_cap_ as *mut allocator<EntryMirror>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422 {
    #[inline]
    pub unsafe fn __relocate_DisassemblyChunk_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DisassemblyChunk,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1047(
            &raw mut (*this).__front_cap_ as *mut allocator<DisassemblyChunk>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_036c {
    #[inline]
    pub unsafe fn __relocate_InternalPropertyMirror_ptr_ref(
        this: *mut Self,
        __first: *mut *mut InternalPropertyMirror,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8967(
            &raw mut (*this).__front_cap_ as *mut allocator<InternalPropertyMirror>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __Cr___split_buffer_size_layout_4213_b4213 {
    #[inline]
    pub unsafe fn __relocate_PrivatePropertyMirror_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PrivatePropertyMirror,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_bc23(
            &raw mut (*this).__front_cap_ as *mut allocator<PrivatePropertyMirror>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_54b1 {
    #[inline]
    pub unsafe fn __relocate_PropertyMirror_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PropertyMirror,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_23ab(
            &raw mut (*this).__front_cap_ as *mut allocator<PropertyMirror>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4428 {
    #[inline]
    pub unsafe fn __relocate_String16_ptr_ref(
        this: *mut Self,
        __first: *mut *mut String16,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_String16_String16_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<String16>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_20a4 {
    #[inline]
    pub unsafe fn __relocate_ProfileDescriptor_ptr_ref(
        this: *mut Self,
        __first: *mut *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3144(
            &raw mut (*this).__front_cap_ as *mut allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f3c9 {
    #[inline]
    pub unsafe fn __relocate_with_pivot_CachedDebuggingCode_ptr(
        this: *mut Self,
        __pivot: *mut DebugInfoImpl_CachedDebuggingCode,
        __first: *mut *mut DebugInfoImpl_CachedDebuggingCode,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_e7f2(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugInfoImpl_CachedDebuggingCode>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_e7f2(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugInfoImpl_CachedDebuggingCode>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
///
impl rt::Destroy for __Cr___split_buffer_03b59<FastIterateArray_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FastIterateArray_Entry>) {
        __Cr___split_buffer_03b59::<FastIterateArray_Entry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RawMachineAssembler_MakeReschedulable_LoopHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RawMachineAssembler_MakeReschedulable_LoopHeader>) {
        __Cr___split_buffer_03b59::<RawMachineAssembler_MakeReschedulable_LoopHeader>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut Formatter_State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut Formatter_State>) {
        __Cr___split_buffer_1b0b7::<*mut Formatter_State>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<StackTraceDebugDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<StackTraceDebugDetails>) {
        __Cr___split_buffer_03b59::<StackTraceDebugDetails>::__Cr_dtor_455e5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut i8>) {
        __Cr___split_buffer_03b59::<*mut i8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<i8>) {
        __Cr___split_buffer_03b59::<i8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<u16>) {
        __Cr___split_buffer_03b59::<u16>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const i8>) {
        __Cr___split_buffer_03b59::<*const i8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const HeapObjectHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const HeapObjectHeader>) {
        __Cr___split_buffer_03b59::<*const HeapObjectHeader>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const CpuProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const CpuProfileNode>) {
        __Cr___split_buffer_03b59::<*const CpuProfileNode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const TemplateHashMapEntry_d008> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const TemplateHashMapEntry_d008>) {
        __Cr___split_buffer_03b59::<*const TemplateHashMapEntry_d008>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const ProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const ProfileNode>) {
        __Cr___split_buffer_03b59::<*const ProfileNode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const NodeBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const NodeBase>) {
        __Cr___split_buffer_03b59::<*const NodeBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const VirtualObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const VirtualObject>) {
        __Cr___split_buffer_03b59::<*const VirtualObject>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapStatistics_ObjectStatsEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapStatistics_ObjectStatsEntry>) {
        __Cr___split_buffer_03b59::<HeapStatistics_ObjectStatsEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapStatistics_PageStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapStatistics_PageStatistics>) {
        __Cr___split_buffer_03b59::<HeapStatistics_PageStatistics>::__Cr_dtor_919df(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics>) {
        __Cr___split_buffer_03b59::<HeapStatistics_SpaceStatistics>::__Cr_dtor_ce23f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SweepingState_SweptPageState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SweepingState_SweptPageState>) {
        __Cr___split_buffer_03b59::<SweepingState_SweptPageState>::__Cr_dtor_b6b3f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut BasePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut BasePage>) {
        __Cr___split_buffer_03b59::<*mut BasePage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_4cba {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4cba) { __split_buffer_4cba::__Cr_dtor_f4ee5(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FreeList_Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FreeList_Block>) {
        __Cr___split_buffer_03b59::<FreeList_Block>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut HeapBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut HeapBase>) {
        __Cr___split_buffer_03b59::<*mut HeapBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut MoveListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut MoveListener>) {
        __Cr___split_buffer_03b59::<*mut MoveListener>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut NormalPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut NormalPage>) {
        __Cr___split_buffer_03b59::<*mut NormalPage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut NormalPageSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut NormalPageSpace>) {
        __Cr___split_buffer_03b59::<*mut NormalPageSpace>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut PageMemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut PageMemoryRegion>) {
        __Cr___split_buffer_03b59::<*mut PageMemoryRegion>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PreFinalizer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PreFinalizer>) {
        __Cr___split_buffer_03b59::<PreFinalizer>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut StatsCollector_AllocationObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut StatsCollector_AllocationObserver>) {
        __Cr___split_buffer_03b59::<*mut StatsCollector_AllocationObserver>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Sweeper_SweepingOnMutatorThreadObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Sweeper_SweepingOnMutatorThreadObserver>) {
        __Cr___split_buffer_03b59::<*mut Sweeper_SweepingOnMutatorThreadObserver>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<f64>) {
        __Cr___split_buffer_03b59::<f64>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<f32>) {
        __Cr___split_buffer_03b59::<f32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_Local_fcd1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Local_fcd1) { __split_buffer_Local_fcd1::__Cr_dtor_f47d5(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Locale>) {
        __Cr___split_buffer_03b59::<Locale>::__Cr_dtor_3d2f0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<UnicodeString>) {
        __Cr___split_buffer_03b59::<UnicodeString>::__Cr_dtor_c686c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut i32>) {
        __Cr___split_buffer_1b0b7::<*mut i32>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<i32>) {
        __Cr___split_buffer_03b59::<i32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<isize>) {
        __Cr___split_buffer_03b59::<isize>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<u8>) {
        __Cr___split_buffer_03b59::<u8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut __state_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut __state_i8>) {
        __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__state_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__state_i8>) {
        __Cr___split_buffer_03b59::<__state_i8>::__Cr_dtor_51758(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<sub_match<*const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<sub_match<*const i8>>) {
        __Cr___split_buffer_03b59::<sub_match<*const i8>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_pair_i8_i8_2acf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_i8_i8_2acf) {
        __split_buffer_pair_i8_i8_2acf::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_7e35 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7e35) { __split_buffer_7e35::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_deef {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_deef) { __split_buffer_deef::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_pair_i32_i32_c30a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_i32_i32_c30a) {
        __split_buffer_pair_i32_i32_c30a::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_pair_i32_usize_e340 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_i32_usize_e340) {
        __split_buffer_pair_i32_usize_e340::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_bd57 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_bd57) { __split_buffer_bd57::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_1bda {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1bda) { __split_buffer_1bda::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_abb0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_abb0) { __split_buffer_abb0::__Cr_dtor_4f971(this) }
}

impl rt::Destroy for __split_buffer_46fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_46fe) { __split_buffer_46fe::__Cr_dtor_2dbef(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_9527> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_9527>) {
        __Cr___split_buffer_03b59::<pair_9527>::__Cr_dtor_316c5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool>) {
        __Cr___split_buffer_03b59::<pair_shared_ptr_NativeModule_bool>::__Cr_dtor_6a12e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8>) {
        __Cr___split_buffer_03b59::<pair_span_const_u8_span_const_u8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_span_const_u8_f2cd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_span_const_u8_f2cd>) {
        __Cr___split_buffer_03b59::<pair_span_const_u8_f2cd>::__Cr_dtor_fa916(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_const_string_f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_const_string_f64>) {
        __Cr___split_buffer_03b59::<pair_const_string_f64>::__Cr_dtor_63f4f(this)
    }
}

impl rt::Destroy for __split_buffer_pair_u32_u8_cbd1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_u32_u8_cbd1) {
        __split_buffer_pair_u32_u8_cbd1::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_pair_u32_u32_7662 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_u32_u32_7662) {
        __split_buffer_pair_u32_u32_7662::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_u32_CallTargetVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_u32_CallTargetVector>) {
        __Cr___split_buffer_03b59::<pair_u32_CallTargetVector>::__Cr_dtor_3c4b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_55b09> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_55b09>) {
        __Cr___split_buffer_03b59::<__Cr_pair_u32_UnresolvedForwardRef_55b09>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_a616e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_a616e>) {
        __Cr___split_buffer_03b59::<__Cr_pair_u32_UnresolvedForwardRef_a616e>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_0232b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_0232b>) {
        __Cr___split_buffer_03b59::<__Cr_pair_fn_void_ptr_0232b>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_3058 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3058) { __split_buffer_3058::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_pair_usize_u32_714f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_usize_u32_714f) {
        __split_buffer_pair_usize_u32_714f::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_4b9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4b9f) { __split_buffer_4b9f::__Cr_dtor_2dbef(this) }
}

impl rt::Destroy for __split_buffer_pair_usize_usize_1f82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_usize_usize_1f82) {
        __split_buffer_pair_usize_usize_1f82::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_a552 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_a552) { __split_buffer_a552::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr>) {
        __Cr___split_buffer_03b59::<pair_Global_Context_const_i8_ptr>::__Cr_dtor_33378(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_JSDispatchHandle_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_JSDispatchHandle_u16>) {
        __Cr___split_buffer_03b59::<pair_JSDispatchHandle_u16>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_eb1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_eb1c) { __split_buffer_eb1c::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_41d9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_41d9>) {
        __Cr___split_buffer_03b59::<pair_41d9>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_Handle_Object_Handle_Object> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_Handle_Object_Handle_Object>) {
        __Cr___split_buffer_03b59::<pair_Handle_Object_Handle_Object>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_a11d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_a11d>) {
        __Cr___split_buffer_03b59::<pair_a11d>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_1640> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_1640>) {
        __Cr___split_buffer_03b59::<pair_1640>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_Literal_ptr_f5fa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_Literal_ptr_f5fa>) {
        __Cr___split_buffer_03b59::<pair_Literal_ptr_f5fa>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_Literal_ptr_7e99> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_Literal_ptr_7e99>) {
        __Cr___split_buffer_03b59::<pair_Literal_ptr_7e99>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_5486 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_5486) { __split_buffer_5486::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32>) {
        __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __split_buffer_3247 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3247) { __split_buffer_3247::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_6c13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6c13) { __split_buffer_6c13::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_9d88 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9d88) { __split_buffer_9d88::__Cr_dtor_2dbef(this) }
}

impl rt::Destroy for __split_buffer_42a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_42a7) { __split_buffer_42a7::__Cr_dtor_04977(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_b2c61> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_b2c61>) {
        __Cr___split_buffer_03b59::<__Cr_pair_fn_void_ptr_b2c61>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut __Cr_pair_fn_void_ptr_77475> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut __Cr_pair_fn_void_ptr_77475>) {
        __Cr___split_buffer_1b0b7::<*mut __Cr_pair_fn_void_ptr_77475>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_77475> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_77475>) {
        __Cr___split_buffer_03b59::<__Cr_pair_fn_void_ptr_77475>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<BackingStore>>) {
        __Cr___split_buffer_03b59::<shared_ptr<BackingStore>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __split_buffer_be6a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_be6a) { __split_buffer_be6a::__Cr_dtor_f1385(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<crate::src::objects::backing_store::BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<shared_ptr<crate::src::objects::backing_store::BackingStore>>,
    ) {
        __Cr___split_buffer_03b59::<shared_ptr<crate::src::objects::backing_store::BackingStore>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<NativeModule>>) {
        __Cr___split_buffer_03b59::<shared_ptr<NativeModule>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<StreamingDecoder_SectionBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<StreamingDecoder_SectionBuffer>>) {
        __Cr___split_buffer_03b59::<shared_ptr<StreamingDecoder_SectionBuffer>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<AsyncStackTrace>>) {
        __Cr___split_buffer_03b59::<shared_ptr<AsyncStackTrace>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<V8DebuggerScript>>) {
        __Cr___split_buffer_03b59::<shared_ptr<V8DebuggerScript>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __split_buffer_span_const_i8_c8cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_span_const_i8_c8cd) {
        __split_buffer_span_const_i8_c8cd::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_ssub_match_35cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ssub_match_35cc) {
        __split_buffer_ssub_match_35cc::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_string_view_d355 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_view_d355) {
        __split_buffer_string_view_d355::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_u32_u32_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_u32_u32_u32>) {
        __Cr___split_buffer_03b59::<tuple_u32_u32_u32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_Flag_ptr_Flag_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_Flag_ptr_Flag_ptr>) {
        __Cr___split_buffer_03b59::<tuple_Flag_ptr_Flag_ptr>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_Tagged_HeapObject_SlotType_usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_Tagged_HeapObject_SlotType_usize>) {
        __Cr___split_buffer_03b59::<tuple_Tagged_HeapObject_SlotType_usize>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_i8_array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_i8_array>) {
        __Cr___split_buffer_03b59::<unique_ptr_i8_array>::__Cr_dtor_27a2f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_BaseSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_BaseSpace>) {
        __Cr___split_buffer_03b59::<unique_ptr_BaseSpace>::__Cr_dtor_02ff5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_array_PersistentNode_256> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_array_PersistentNode_256>) {
        __Cr___split_buffer_03b59::<unique_ptr_array_PersistentNode_256>::__Cr_dtor_07d8d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Node>) {
        __Cr___split_buffer_03b59::<unique_ptr_Node>::__Cr_dtor_5e519(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut unique_ptr_IdleTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut unique_ptr_IdleTask>) {
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_IdleTask>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_Task_abff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_Task_abff1>) {
        __Cr___split_buffer_1b0b7::<*mut __Cr_unique_ptr_Task_abff1>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_Task_abff1>::__Cr_dtor_12c55(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ParallelItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ParallelItem>) {
        __Cr___split_buffer_03b59::<unique_ptr_ParallelItem>::__Cr_dtor_e1d5f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_TaskState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_TaskState>) {
        __Cr___split_buffer_03b59::<unique_ptr_TaskState>::__Cr_dtor_c850b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CpuProfile> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CpuProfile>) {
        __Cr___split_buffer_03b59::<unique_ptr_CpuProfile>::__Cr_dtor_4fe81(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Evacuator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Evacuator>) {
        __Cr___split_buffer_03b59::<unique_ptr_Evacuator>::__Cr_dtor_171c0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_HeapSnapshot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_HeapSnapshot>) {
        __Cr___split_buffer_03b59::<unique_ptr_HeapSnapshot>::__Cr_dtor_5a944(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Scavenger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Scavenger>) {
        __Cr___split_buffer_03b59::<unique_ptr_Scavenger>::__Cr_dtor_c6b13(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_BlockVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_BlockVector>) {
        __Cr___split_buffer_03b59::<unique_ptr_BlockVector>::__Cr_dtor_cae4a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut unique_ptr_TurbofanCompilationJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut unique_ptr_TurbofanCompilationJob>) {
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_TurbofanCompilationJob>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_TurbofanCompilationJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_TurbofanCompilationJob>) {
        __Cr___split_buffer_03b59::<unique_ptr_TurbofanCompilationJob>::__Cr_dtor_65a8b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_UpdatingItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_UpdatingItem>) {
        __Cr___split_buffer_03b59::<unique_ptr_UpdatingItem>::__Cr_dtor_7894c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut unique_ptr_DelayedEventBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut unique_ptr_DelayedEventBase>) {
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_DelayedEventBase>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_QueueImpl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_QueueImpl>) {
        __Cr___split_buffer_03b59::<unique_ptr_QueueImpl>::__Cr_dtor_3094d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_AsyncCompileJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_AsyncCompileJob>) {
        __Cr___split_buffer_03b59::<unique_ptr_AsyncCompileJob>::__Cr_dtor_3748d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CompilationEventCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CompilationEventCallback>) {
        __Cr___split_buffer_03b59::<unique_ptr_CompilationEventCallback>::__Cr_dtor_59290(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_StackMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_StackMemory>) {
        __Cr___split_buffer_03b59::<unique_ptr_StackMemory>::__Cr_dtor_264ce(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_WasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_WasmCode>) {
        __Cr___split_buffer_03b59::<unique_ptr_WasmCode>::__Cr_dtor_3ba13(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_WorkerThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_WorkerThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_WorkerThread>::__Cr_dtor_2b689(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk>) {
        __Cr___split_buffer_03b59::<unique_ptr_TraceBufferChunk>::__Cr_dtor_848d5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut unique_ptr_V8ConsoleMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut unique_ptr_V8ConsoleMessage>) {
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_V8ConsoleMessage>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_V8DebuggerScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_V8DebuggerScript>) {
        __Cr___split_buffer_03b59::<unique_ptr_V8DebuggerScript>::__Cr_dtor_b932d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_Inspectable_231ba>::__Cr_dtor_6672a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_25ae3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_25ae3>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_SearchMatch_25ae3>::__Cr_dtor_a342a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_BreakLocation>) {
        __Cr___split_buffer_03b59::<unique_ptr_BreakLocation>::__Cr_dtor_9da3e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_bd9ae> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_bd9ae>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_CallFrame_bd9ae>::__Cr_dtor_7983e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_DebugSymbols> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_DebugSymbols>) {
        __Cr___split_buffer_03b59::<unique_ptr_DebugSymbols>::__Cr_dtor_a8924(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Location> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Location>) {
        __Cr___split_buffer_03b59::<unique_ptr_Location>::__Cr_dtor_4564e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_LocationRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_LocationRange>) {
        __Cr___split_buffer_03b59::<unique_ptr_LocationRange>::__Cr_dtor_a9929(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ResolvedBreakpoint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ResolvedBreakpoint>) {
        __Cr___split_buffer_03b59::<unique_ptr_ResolvedBreakpoint>::__Cr_dtor_d2327(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Scope>) {
        __Cr___split_buffer_03b59::<unique_ptr_Scope>::__Cr_dtor_25028(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ScriptPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ScriptPosition>) {
        __Cr___split_buffer_03b59::<unique_ptr_ScriptPosition>::__Cr_dtor_c3c58(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_f5056> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_f5056>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_SearchMatch_f5056>::__Cr_dtor_08315(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CollectGarbageCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CollectGarbageCallback>) {
        __Cr___split_buffer_03b59::<unique_ptr_CollectGarbageCallback>::__Cr_dtor_e3493(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileNode>) {
        __Cr___split_buffer_03b59::<unique_ptr_SamplingHeapProfileNode>::__Cr_dtor_b0ada(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileSample> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileSample>) {
        __Cr___split_buffer_03b59::<unique_ptr_SamplingHeapProfileSample>::__Cr_dtor_fe6b0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CoverageRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CoverageRange>) {
        __Cr___split_buffer_03b59::<unique_ptr_CoverageRange>::__Cr_dtor_f19b0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_FunctionCoverage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_FunctionCoverage>) {
        __Cr___split_buffer_03b59::<unique_ptr_FunctionCoverage>::__Cr_dtor_3c1ba(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_PositionTickInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_PositionTickInfo>) {
        __Cr___split_buffer_03b59::<unique_ptr_PositionTickInfo>::__Cr_dtor_f6c6d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ProfileNode>) {
        __Cr___split_buffer_03b59::<unique_ptr_ProfileNode>::__Cr_dtor_188c0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ScriptCoverage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ScriptCoverage>) {
        __Cr___split_buffer_03b59::<unique_ptr_ScriptCoverage>::__Cr_dtor_dbb17(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CallArgument> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CallArgument>) {
        __Cr___split_buffer_03b59::<unique_ptr_CallArgument>::__Cr_dtor_980fa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_2b440> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_2b440>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_CallFrame_2b440>::__Cr_dtor_a09b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_EntryPreview> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_EntryPreview>) {
        __Cr___split_buffer_03b59::<unique_ptr_EntryPreview>::__Cr_dtor_be5bb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_InternalPropertyDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_InternalPropertyDescriptor>) {
        __Cr___split_buffer_03b59::<unique_ptr_InternalPropertyDescriptor>::__Cr_dtor_493e2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_PrivatePropertyDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_PrivatePropertyDescriptor>) {
        __Cr___split_buffer_03b59::<unique_ptr_PrivatePropertyDescriptor>::__Cr_dtor_3f8b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_PropertyDescriptor_dfb65> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_PropertyDescriptor_dfb65>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_PropertyDescriptor_dfb65>::__Cr_dtor_f0c33(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_PropertyPreview> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_PropertyPreview>) {
        __Cr___split_buffer_03b59::<unique_ptr_PropertyPreview>::__Cr_dtor_2eb09(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_RemoteObject_46b3c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_RemoteObject_46b3c>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_RemoteObject_46b3c>::__Cr_dtor_ade36(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_c2cac> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_c2cac>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_Domain_c2cac>::__Cr_dtor_213d0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_886c1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_886c1>) {
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_Domain_886c1>::__Cr_dtor_d4185(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Value>) {
        __Cr___split_buffer_03b59::<unique_ptr_Value>::__Cr_dtor_5c280(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unordered_map_9342> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unordered_map_9342>) {
        __Cr___split_buffer_03b59::<unordered_map_9342>::__Cr_dtor_50f1f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84>) {
        __Cr___split_buffer_03b59::<variant_HistogramUpdate_4b84>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_JsType>) {
        __Cr___split_buffer_03b59::<vector_JsType>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_Part> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_Part>) {
        __Cr___split_buffer_03b59::<vector_Part>::__Cr_dtor_08ca5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut vector_DeserializationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut vector_DeserializationUnit>) {
        __Cr___split_buffer_1b0b7::<*mut vector_DeserializationUnit>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_ValueType>) {
        __Cr___split_buffer_03b59::<vector_ValueType>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<weak_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<weak_ptr<NativeModule>>) {
        __Cr___split_buffer_03b59::<weak_ptr<NativeModule>>::__Cr_dtor_a2907(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<u32>) {
        __Cr___split_buffer_03b59::<u32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut usize>) {
        __Cr___split_buffer_03b59::<*mut usize>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_70ae5<usize, StrongRootAllocator_usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_70ae5<usize, StrongRootAllocator_usize>) {
        __Cr___split_buffer_70ae5::<usize, StrongRootAllocator_usize>::__Cr_dtor_d1180(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AllocationProfile_Allocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AllocationProfile_Allocation>) {
        __Cr___split_buffer_03b59::<AllocationProfile_Allocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut AllocationProfile_Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut AllocationProfile_Node>) {
        __Cr___split_buffer_1b0b7::<*mut AllocationProfile_Node>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut AllocationProfile_Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut AllocationProfile_Node>) {
        __Cr___split_buffer_03b59::<*mut AllocationProfile_Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AllocationProfile_Sample> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AllocationProfile_Sample>) {
        __Cr___split_buffer_03b59::<AllocationProfile_Sample>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CompiledWasmModule>) {
        __Cr___split_buffer_03b59::<CompiledWasmModule>::__Cr_dtor_727bc(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CpuProfileDeoptFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CpuProfileDeoptFrame>) {
        __Cr___split_buffer_03b59::<CpuProfileDeoptFrame>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CpuProfileDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CpuProfileDeoptInfo>) {
        __Cr___split_buffer_03b59::<CpuProfileDeoptInfo>::__Cr_dtor_ecfb2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<ArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<ArrayBuffer>>) {
        __Cr___split_buffer_03b59::<Global<ArrayBuffer>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<Object>>) {
        __Cr___split_buffer_03b59::<Global<Object>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<String_>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<String_>>) {
        __Cr___split_buffer_03b59::<Global<String_>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<Script>>) {
        __Cr___split_buffer_03b59::<Global<Script>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapStatsUpdate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapStatsUpdate>) {
        __Cr___split_buffer_03b59::<HeapStatsUpdate>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JitCodeEvent_line_info_t> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JitCodeEvent_line_info_t>) {
        __Cr___split_buffer_03b59::<JitCodeEvent_line_info_t>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Local<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Local<Value>>) {
        __Cr___split_buffer_03b59::<Local<Value>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MemoryRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MemoryRange>) {
        __Cr___split_buffer_03b59::<MemoryRange>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ScriptCompiler_FlexibleExternalSourceStream_Chunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ScriptCompiler_FlexibleExternalSourceStream_Chunk>) {
        __Cr___split_buffer_03b59::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<StartupData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<StartupData>) {
        __Cr___split_buffer_03b59::<StartupData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AddressRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AddressRegion>) {
        __Cr___split_buffer_03b59::<AddressRegion>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DiscriminatedUnion_f0d8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DiscriminatedUnion_f0d8>) {
        __Cr___split_buffer_03b59::<DiscriminatedUnion_f0d8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_JSDispatchHandle_885b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JSDispatchHandle_885b) {
        __split_buffer_JSDispatchHandle_885b::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<UniqueArray<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<UniqueArray<i8>>) {
        __Cr___split_buffer_03b59::<UniqueArray<i8>>::__Cr_dtor_d2b10(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<base_Vector_d161b<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<base_Vector_d161b<i8>>) {
        __Cr___split_buffer_03b59::<base_Vector_d161b<i8>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BreakLocation>) {
        __Cr___split_buffer_03b59::<BreakLocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmScript_DebugSymbols> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmScript_DebugSymbols>) {
        __Cr___split_buffer_03b59::<WasmScript_DebugSymbols>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ParallelItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ParallelItem>) {
        __Cr___split_buffer_03b59::<*mut ParallelItem>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Part> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Part>) {
        __Cr___split_buffer_03b59::<Part>::__Cr_dtor_44e8d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PatternData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PatternData>) {
        __Cr___split_buffer_03b59::<PatternData>::__Cr_dtor_968e1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PatternItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PatternItem>) {
        __Cr___split_buffer_03b59::<PatternItem>::__Cr_dtor_f9989(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SharedFunctionInfoAndCount> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SharedFunctionInfoAndCount>) {
        __Cr___split_buffer_03b59::<SharedFunctionInfoAndCount>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AllocationCounter_AllocationObserverCounter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AllocationCounter_AllocationObserverCounter>) {
        __Cr___split_buffer_03b59::<AllocationCounter_AllocationObserverCounter>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut AllocationTraceNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut AllocationTraceNode>) {
        __Cr___split_buffer_03b59::<*mut AllocationTraceNode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut AllocationTracker_FunctionInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut AllocationTracker_FunctionInfo>) {
        __Cr___split_buffer_03b59::<*mut AllocationTracker_FunctionInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BackgroundMergeTask_NewCompiledDataForCachedSfi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BackgroundMergeTask_NewCompiledDataForCachedSfi>) {
        __Cr___split_buffer_03b59::<BackgroundMergeTask_NewCompiledDataForCachedSfi>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<crate::src::debug::debug::BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<crate::src::debug::debug::BreakLocation>) {
        __Cr___split_buffer_03b59::<crate::src::debug::debug::BreakLocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BuiltinsSorter_BuiltinDensitySlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BuiltinsSorter_BuiltinDensitySlot>) {
        __Cr___split_buffer_03b59::<BuiltinsSorter_BuiltinDensitySlot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ChunkedStream_Chunk<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ChunkedStream_Chunk<u8>>) {
        __Cr___split_buffer_03b59::<ChunkedStream_Chunk<u8>>::__Cr_dtor_d83ef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ChunkedStream_Chunk<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ChunkedStream_Chunk<u16>>) {
        __Cr___split_buffer_03b59::<ChunkedStream_Chunk<u16>>::__Cr_dtor_d83ef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Cluster> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Cluster>) {
        __Cr___split_buffer_03b59::<*mut Cluster>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CodeCommentEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CodeCommentEntry>) {
        __Cr___split_buffer_03b59::<CodeCommentEntry>::__Cr_dtor_a08fd(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut CodeEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut CodeEntry>) {
        __Cr___split_buffer_03b59::<*mut CodeEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CodeEntryAndPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CodeEntryAndPosition>) {
        __Cr___split_buffer_03b59::<CodeEntryAndPosition>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ContextWorklistPair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ContextWorklistPair>) {
        __Cr___split_buffer_03b59::<ContextWorklistPair>::__Cr_dtor_63bd9(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CoverageBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CoverageBlock>) {
        __Cr___split_buffer_03b59::<CoverageBlock>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CoverageFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CoverageFunction>) {
        __Cr___split_buffer_03b59::<CoverageFunction>::__Cr_dtor_142a3(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CoverageScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CoverageScript>) {
        __Cr___split_buffer_03b59::<CoverageScript>::__Cr_dtor_2ab13(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut CpuProfile_SampleInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut CpuProfile_SampleInfo>) {
        __Cr___split_buffer_1b0b7::<*mut CpuProfile_SampleInfo>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement>) {
        __Cr___split_buffer_03b59::<DebugEvaluate_ContextBuilder_ContextChainElement>::__Cr_dtor_3653d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DeferredFinalizationJobData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DeferredFinalizationJobData>) {
        __Cr___split_buffer_03b59::<DeferredFinalizationJobData>::__Cr_dtor_8879f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Deoptimizer_ValueToMaterialize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Deoptimizer_ValueToMaterialize>) {
        __Cr___split_buffer_03b59::<Deoptimizer_ValueToMaterialize>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<Isolate>>) {
        __Cr___split_buffer_03b59::<Deserializer_UnresolvedForwardRef<Isolate>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<LocalIsolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<LocalIsolate>>) {
        __Cr___split_buffer_03b59::<Deserializer_UnresolvedForwardRef<LocalIsolate>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorInfo>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<AccessorInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorPair>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorPair>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<AccessorPair>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<BigInt>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<BigInt>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<BigInt>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<ExposedTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<ExposedTrustedObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<ExposedTrustedObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackCell>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<FeedbackCell>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackVector>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<FeedbackVector>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<FunctionTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<FunctionTemplateInfo>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<FunctionTemplateInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<HeapObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<InstructionStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<InstructionStream>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<InstructionStream>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<InterceptorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<InterceptorInfo>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<InterceptorInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<InternalizedString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<InternalizedString>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<InternalizedString>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<JSMessageObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<JSMessageObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<JSPromise>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<JSPromise>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<JSPromise>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<JSReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<JSReceiver>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<JSReceiver>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<Map>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<Map>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::objects::Object>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
    ) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<crate::src::objects::objects::Object>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::script::Script>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::script::Script>>,
    ) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<crate::src::objects::script::Script>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<SourceTextModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<SourceTextModule>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<SourceTextModule>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::string::String_>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::string::String_>>,
    ) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<crate::src::objects::string::String_>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmModuleObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<WasmModuleObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmTagObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmTagObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<WasmTagObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EmbedderGraphImpl_Edge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EmbedderGraphImpl_Edge>) {
        __Cr___split_buffer_03b59::<EmbedderGraphImpl_Edge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EntrySourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EntrySourceLocation>) {
        __Cr___split_buffer_03b59::<EntrySourceLocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ExternalPointerSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ExternalPointerSlot>) {
        __Cr___split_buffer_03b59::<ExternalPointerSlot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>) {
        __Cr___split_buffer_03b59::<FinalizeUnoptimizedCompilationData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Flag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Flag>) {
        __Cr___split_buffer_03b59::<*mut Flag>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut FunctionLiteral> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut FunctionLiteral>) {
        __Cr___split_buffer_03b59::<*mut FunctionLiteral>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GCCallbacks_CallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GCCallbacks_CallbackData>) {
        __Cr___split_buffer_03b59::<GCCallbacks_CallbackData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GCCallbacksInSafepoint_CallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GCCallbacksInSafepoint_CallbackData>) {
        __Cr___split_buffer_03b59::<GCCallbacksInSafepoint_CallbackData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut GlobalHandles_Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut GlobalHandles_Node>) {
        __Cr___split_buffer_03b59::<*mut GlobalHandles_Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GlobalHandles_PendingPhantomCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GlobalHandles_PendingPhantomCallback>) {
        __Cr___split_buffer_03b59::<GlobalHandles_PendingPhantomCallback>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<BytecodeArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<BytecodeArray>>) {
        __Cr___split_buffer_03b59::<Handle<BytecodeArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<Code>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<Code>>) {
        __Cr___split_buffer_03b59::<Handle<Code>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<HeapObject>>) {
        __Cr___split_buffer_03b59::<Handle<HeapObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<JSFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<JSFunction>>) {
        __Cr___split_buffer_03b59::<Handle<JSFunction>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<JSObject>>) {
        __Cr___split_buffer_03b59::<Handle<JSObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<JSTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<JSTypedArray>>) {
        __Cr___split_buffer_03b59::<Handle<JSTypedArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<NativeContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<NativeContext>>) {
        __Cr___split_buffer_03b59::<Handle<NativeContext>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<crate::src::objects::objects::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<crate::src::objects::objects::Object>>) {
        __Cr___split_buffer_03b59::<Handle<crate::src::objects::objects::Object>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<PrototypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<PrototypeInfo>>) {
        __Cr___split_buffer_03b59::<Handle<PrototypeInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<ScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<ScopeInfo>>) {
        __Cr___split_buffer_03b59::<Handle<ScopeInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<crate::src::objects::script::Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<crate::src::objects::script::Script>>) {
        __Cr___split_buffer_03b59::<Handle<crate::src::objects::script::Script>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<SharedFunctionInfo>>) {
        __Cr___split_buffer_03b59::<Handle<SharedFunctionInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<Union_JSObject_bc8a>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<Union_JSObject_bc8a>>) {
        __Cr___split_buffer_03b59::<Handle<Union_JSObject_bc8a>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut HeapEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut HeapEntry>) {
        __Cr___split_buffer_1b0b7::<*mut HeapEntry>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut HeapGraphEdge>) {
        __Cr___split_buffer_1b0b7::<*mut HeapGraphEdge>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut HeapGraphEdge>) {
        __Cr___split_buffer_03b59::<*mut HeapGraphEdge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut HeapObjectAllocationTracker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut HeapObjectAllocationTracker>) {
        __Cr___split_buffer_03b59::<*mut HeapObjectAllocationTracker>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapObjectsMap_EntryInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapObjectsMap_EntryInfo>) {
        __Cr___split_buffer_03b59::<HeapObjectsMap_EntryInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HeapObjectsMap_TimeInterval> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HeapObjectsMap_TimeInterval>) {
        __Cr___split_buffer_03b59::<HeapObjectsMap_TimeInterval>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<IsCompiledScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<IsCompiledScope>) {
        __Cr___split_buffer_03b59::<IsCompiledScope>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Isolate>) {
        __Cr___split_buffer_03b59::<*mut Isolate>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u8>>) {
        __Cr___split_buffer_03b59::<JsonParser_JsonContinuation<u8>>::__Cr_dtor_eb71b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u16>>) {
        __Cr___split_buffer_03b59::<JsonParser_JsonContinuation<u16>>::__Cr_dtor_eb71b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JumpOptimizationInfo_JumpInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JumpOptimizationInfo_JumpInfo>) {
        __Cr___split_buffer_03b59::<JumpOptimizationInfo_JumpInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JumpTableInfoEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JumpTableInfoEntry>) {
        __Cr___split_buffer_03b59::<JumpTableInfoEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut LargePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut LargePage>) {
        __Cr___split_buffer_03b59::<*mut LargePage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut LazyCompileDispatcher_Job> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut LazyCompileDispatcher_Job>) {
        __Cr___split_buffer_03b59::<*mut LazyCompileDispatcher_Job>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Array>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Array>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Array>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Context>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Context>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Message>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Message>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Module>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Module>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Name>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Name>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Name>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Value>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Value>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut LogEventListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut LogEventListener>) {
        __Cr___split_buffer_03b59::<*mut LogEventListener>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MachineType>) {
        __Cr___split_buffer_03b59::<MachineType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>) {
        __Cr___split_buffer_03b59::<MemoryPool_PooledVirtualMemory>::__Cr_dtor_e5d0d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut MigrationObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut MigrationObserver>) {
        __Cr___split_buffer_03b59::<*mut MigrationObserver>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut MutablePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut MutablePage>) {
        __Cr___split_buffer_03b59::<*mut MutablePage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut crate::src::heap::normal_page::NormalPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut crate::src::heap::normal_page::NormalPage>) {
        __Cr___split_buffer_03b59::<*mut crate::src::heap::normal_page::NormalPage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<NumberFormatSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<NumberFormatSpan>) {
        __Cr___split_buffer_03b59::<NumberFormatSpan>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ObjectStats_ObjectData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ObjectStats_ObjectData>) {
        __Cr___split_buffer_03b59::<ObjectStats_ObjectData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<OptimizedCompilationInfo_InlinedFunctionHolder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<OptimizedCompilationInfo_InlinedFunctionHolder>) {
        __Cr___split_buffer_03b59::<OptimizedCompilationInfo_InlinedFunctionHolder>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_Declaration_0ba8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Declaration_0ba8) {
        __split_buffer_Declaration_0ba8::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ParserBase_DeclarationParsingResult_Declaration<PreParser>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<ParserBase_DeclarationParsingResult_Declaration<PreParser>>,
    ) {
        __Cr___split_buffer_03b59::<ParserBase_DeclarationParsingResult_Declaration<PreParser>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PerClientSafepointData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PerClientSafepointData>) {
        __Cr___split_buffer_03b59::<PerClientSafepointData>::__Cr_dtor_445f6(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PinnedObjectEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PinnedObjectEntry>) {
        __Cr___split_buffer_03b59::<PinnedObjectEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PooledPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PooledPage>) {
        __Cr___split_buffer_03b59::<PooledPage>::__Cr_dtor_52ed2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Position> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Position>) {
        __Cr___split_buffer_03b59::<Position>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PrivateMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PrivateMember>) {
        __Cr___split_buffer_03b59::<PrivateMember>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ProfileNode>) {
        __Cr___split_buffer_03b59::<*mut ProfileNode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ReadOnlyArtifacts_ExternalPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ReadOnlyArtifacts_ExternalPointerRegistryEntry>) {
        __Cr___split_buffer_03b59::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ReadOnlyArtifacts_TrustedPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ReadOnlyArtifacts_TrustedPointerRegistryEntry>) {
        __Cr___split_buffer_03b59::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ReadOnlyPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ReadOnlyPage>) {
        __Cr___split_buffer_03b59::<*mut ReadOnlyPage>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Scope>) {
        __Cr___split_buffer_03b59::<*mut Scope>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_Segment_9d24 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Segment_9d24) { __split_buffer_Segment_9d24::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_Segment_9e3d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Segment_9e3d) { __split_buffer_Segment_9e3d::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_Segment_3544 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Segment_3544) { __split_buffer_Segment_3544::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_Segment_9092 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Segment_9092) { __split_buffer_Segment_9092::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SegmentsIterator_Segment_CompactionResult_Stream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SegmentsIterator_Segment_CompactionResult_Stream>) {
        __Cr___split_buffer_03b59::<SegmentsIterator_Segment_CompactionResult_Stream>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SerializeEmbedderFieldsCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SerializeEmbedderFieldsCallback>) {
        __Cr___split_buffer_03b59::<SerializeEmbedderFieldsCallback>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Serializer_BackrefLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Serializer_BackrefLocation>) {
        __Cr___split_buffer_03b59::<Serializer_BackrefLocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SnapshotCreatorImpl_SerializableContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SnapshotCreatorImpl_SerializableContext>) {
        __Cr___split_buffer_03b59::<SnapshotCreatorImpl_SerializableContext>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut SnapshotData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut SnapshotData>) {
        __Cr___split_buffer_03b59::<*mut SnapshotData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourcePositionInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourcePositionInfo>) {
        __Cr___split_buffer_03b59::<SourcePositionInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourcePositionTable_SourcePositionTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourcePositionTable_SourcePositionTuple>) {
        __Cr___split_buffer_03b59::<SourcePositionTable_SourcePositionTuple>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourceScopeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourceScopeInfo>) {
        __Cr___split_buffer_03b59::<SourceScopeInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourceScopeUse> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourceScopeUse>) {
        __Cr___split_buffer_03b59::<SourceScopeUse>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Sweeper_ConcurrentMajorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Sweeper_ConcurrentMajorSweeper>) {
        __Cr___split_buffer_03b59::<Sweeper_ConcurrentMajorSweeper>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Sweeper_ConcurrentMinorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Sweeper_ConcurrentMinorSweeper>) {
        __Cr___split_buffer_03b59::<Sweeper_ConcurrentMinorSweeper>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<internal_Tagged_c3d49<crate::src::objects::contexts::Context>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>,
    ) {
        __Cr___split_buffer_03b59::<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>::__Cr_dtor_ac4b1(
            this,
        )
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Tagged_HeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Tagged_HeapObject>) {
        __Cr___split_buffer_03b59::<Tagged_HeapObject>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Tagged_Object> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Tagged_Object>) {
        __Cr___split_buffer_03b59::<Tagged_Object>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<internal_Tagged_c3d49<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<internal_Tagged_c3d49<SharedFunctionInfo>>) {
        __Cr___split_buffer_03b59::<internal_Tagged_c3d49<SharedFunctionInfo>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<internal_Tagged_c3d49<WeakArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<internal_Tagged_c3d49<WeakArrayList>>) {
        __Cr___split_buffer_03b59::<internal_Tagged_c3d49<WeakArrayList>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_c23f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c23f) { __split_buffer_c23f::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TracedNodeBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TracedNodeBlock>) {
        __Cr___split_buffer_03b59::<*mut TracedNodeBlock>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TranslatedFrame_iterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TranslatedFrame_iterator>) {
        __Cr___split_buffer_03b59::<TranslatedFrame_iterator>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TranslatedState_ObjectPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TranslatedState_ObjectPosition>) {
        __Cr___split_buffer_03b59::<TranslatedState_ObjectPosition>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TrustedPointerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TrustedPointerTableEntry>) {
        __Cr___split_buffer_03b59::<*mut TrustedPointerTableEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut TurbofanCompilationJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut TurbofanCompilationJob>) {
        __Cr___split_buffer_1b0b7::<*mut *mut TurbofanCompilationJob>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypedSlots_TypedSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypedSlots_TypedSlot>) {
        __Cr___split_buffer_03b59::<TypedSlots_TypedSlot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk>) {
        __Cr___split_buffer_03b59::<Utf8ExternalStreamingStream_Chunk>::__Cr_dtor_fe20f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Variable>) {
        __Cr___split_buffer_03b59::<*mut Variable>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<VirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<VirtualMemory>) {
        __Cr___split_buffer_03b59::<VirtualMemory>::__Cr_dtor_6ebfe(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>) {
        __Cr___split_buffer_03b59::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Zone> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Zone>) {
        __Cr___split_buffer_03b59::<*mut Zone>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BaselineCompilerTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BaselineCompilerTask>) {
        __Cr___split_buffer_03b59::<BaselineCompilerTask>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut BasicBlock>) {
        __Cr___split_buffer_03b59::<*mut BasicBlock>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut CodeAssemblerExceptionHandlerLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut CodeAssemblerExceptionHandlerLabel>) {
        __Cr___split_buffer_03b59::<*mut CodeAssemblerExceptionHandlerLabel>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Edge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Edge>) {
        __Cr___split_buffer_03b59::<Edge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut MoveOperands> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut MoveOperands>) {
        __Cr___split_buffer_03b59::<*mut MoveOperands>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut Node>) {
        __Cr___split_buffer_1b0b7::<*mut *mut Node>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Node>) {
        __Cr___split_buffer_03b59::<*mut Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ZoneStats_StatsScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ZoneStats_StatsScope>) {
        __Cr___split_buffer_03b59::<*mut ZoneStats_StatsScope>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GraphBuildingNodeProcessor_GeneratorSplitEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GraphBuildingNodeProcessor_GeneratorSplitEdge>) {
        __Cr___split_buffer_03b59::<GraphBuildingNodeProcessor_GeneratorSplitEdge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_basic_block::BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_basic_block::BasicBlock>) {
        __Cr___split_buffer_03b59::<*mut crate::src::maglev::maglev_basic_block::BasicBlock>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut DeferredCodeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut DeferredCodeInfo>) {
        __Cr___split_buffer_03b59::<*mut DeferredCodeInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut EagerDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut EagerDeoptInfo>) {
        __Cr___split_buffer_03b59::<*mut EagerDeoptInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_StackEntry_aaf7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_StackEntry_aaf7) {
        __split_buffer_StackEntry_aaf7::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut LazyDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut LazyDeoptInfo>) {
        __Cr___split_buffer_03b59::<*mut LazyDeoptInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes>) {
        __Cr___split_buffer_03b59::<LiveRangeAndNextUseProcessor_LoopUsedNodes>::__Cr_dtor_b74e5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_ir::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_ir::Node>) {
        __Cr___split_buffer_03b59::<*mut crate::src::maglev::maglev_ir::Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut NodeBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut NodeBase>) {
        __Cr___split_buffer_03b59::<*mut NodeBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<StraightForwardRegisterAllocator_SpillSlotInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<StraightForwardRegisterAllocator_SpillSlotInfo>) {
        __Cr___split_buffer_03b59::<StraightForwardRegisterAllocator_SpillSlotInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut VirtualObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut VirtualObject>) {
        __Cr___split_buffer_03b59::<*mut VirtualObject>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BytecodeArgument> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BytecodeArgument>) {
        __Cr___split_buffer_03b59::<BytecodeArgument>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BytecodeArgumentCheck> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BytecodeArgumentCheck>) {
        __Cr___split_buffer_03b59::<BytecodeArgumentCheck>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BytecodeArgumentMapping> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BytecodeArgumentMapping>) {
        __Cr___split_buffer_03b59::<BytecodeArgumentMapping>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CompilationUnitQueues_BigUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CompilationUnitQueues_BigUnit>) {
        __Cr___split_buffer_03b59::<CompilationUnitQueues_BigUnit>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CompilationUnitQueues_NonblockingPriorityUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CompilationUnitQueues_NonblockingPriorityUnit>) {
        __Cr___split_buffer_03b59::<CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder>) {
        __Cr___split_buffer_03b59::<DebugSideTableBuilder_EntryBuilder>::__Cr_dtor_346c3(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WeakScriptHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WeakScriptHandle>) {
        __Cr___split_buffer_03b59::<WeakScriptHandle>::__Cr_dtor_10f47(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>>) {
        __Cr___split_buffer_03b59::<AdaptiveMap<WireBytesRef>>::__Cr_dtor_b13ee(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CanonicalTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CanonicalTypeIndex>) {
        __Cr___split_buffer_03b59::<CanonicalTypeIndex>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CustomSectionOffset> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CustomSectionOffset>) {
        __Cr___split_buffer_03b59::<CustomSectionOffset>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode>) {
        __Cr___split_buffer_03b59::<DebugInfoImpl_CachedDebuggingCode>::__Cr_dtor_7ddfa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugSideTable_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugSideTable_Entry>) {
        __Cr___split_buffer_03b59::<DebugSideTable_Entry>::__Cr_dtor_4ee30(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugSideTable_Entry_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugSideTable_Entry_Value>) {
        __Cr___split_buffer_03b59::<DebugSideTable_Entry_Value>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DeserializationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DeserializationUnit>) {
        __Cr___split_buffer_03b59::<DeserializationUnit>::__Cr_dtor_c24f5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GlobalTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GlobalTraceEntry>) {
        __Cr___split_buffer_03b59::<GlobalTraceEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut InliningTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut InliningTree>) {
        __Cr___split_buffer_03b59::<*mut InliningTree>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LabelInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LabelInfo>) {
        __Cr___split_buffer_03b59::<LabelInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MemoryTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MemoryTraceEntry>) {
        __Cr___split_buffer_03b59::<MemoryTraceEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ModuleTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ModuleTypeIndex>) {
        __Cr___split_buffer_03b59::<ModuleTypeIndex>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MultiLineStringBuilder_Line> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MultiLineStringBuilder_Line>) {
        __Cr___split_buffer_03b59::<MultiLineStringBuilder_Line>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<NativeModule_CodeSpaceData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<NativeModule_CodeSpaceData>) {
        __Cr___split_buffer_03b59::<NativeModule_CodeSpaceData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<OffsetsProvider_RecGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<OffsetsProvider_RecGroup>) {
        __Cr___split_buffer_03b59::<OffsetsProvider_RecGroup>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypeDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypeDefinition>) {
        __Cr___split_buffer_03b59::<TypeDefinition>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<UnpublishedWasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<UnpublishedWasmCode>) {
        __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__Cr_dtor_c3a9e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ValueType>) {
        __Cr___split_buffer_03b59::<ValueType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut WasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut WasmCode>) {
        __Cr___split_buffer_03b59::<*mut WasmCode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmCompilationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmCompilationResult>) {
        __Cr___split_buffer_03b59::<WasmCompilationResult>::__Cr_dtor_44a55(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmCompilationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmCompilationUnit>) {
        __Cr___split_buffer_03b59::<WasmCompilationUnit>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmDataSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmDataSegment>) {
        __Cr___split_buffer_03b59::<WasmDataSegment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmElemSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmElemSegment>) {
        __Cr___split_buffer_03b59::<WasmElemSegment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmExport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmExport>) {
        __Cr___split_buffer_03b59::<WasmExport>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmFunction>) {
        __Cr___split_buffer_03b59::<WasmFunction>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut WasmFunctionBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut WasmFunctionBuilder>) {
        __Cr___split_buffer_03b59::<*mut WasmFunctionBuilder>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmGlobal>) {
        __Cr___split_buffer_03b59::<WasmGlobal>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmImport>) {
        __Cr___split_buffer_03b59::<WasmImport>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmInitExpr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmInitExpr>) {
        __Cr___split_buffer_03b59::<WasmInitExpr>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmMemory>) {
        __Cr___split_buffer_03b59::<WasmMemory>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmStringRefLiteral> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmStringRefLiteral>) {
        __Cr___split_buffer_03b59::<WasmStringRefLiteral>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmTable>) {
        __Cr___split_buffer_03b59::<WasmTable>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmTag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmTag>) {
        __Cr___split_buffer_03b59::<WasmTag>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WireBytesRef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WireBytesRef>) {
        __Cr___split_buffer_03b59::<WireBytesRef>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ExportData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ExportData>) {
        __Cr___split_buffer_03b59::<ExportData>::__Cr_dtor_7d0c2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalMark> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalMark>) {
        __Cr___split_buffer_03b59::<GarbageCollectionFullMainThreadIncrementalMark>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalSweep> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalSweep>) {
        __Cr___split_buffer_03b59::<GarbageCollectionFullMainThreadIncrementalSweep>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry>) {
        __Cr___split_buffer_03b59::<DefaultForegroundTaskRunner_DelayedEntry>::__Cr_dtor_d59d8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut DefaultWorkerThreadsTaskRunner_WorkerThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>) {
        __Cr___split_buffer_03b59::<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Sampler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Sampler>) {
        __Cr___split_buffer_03b59::<*mut Sampler>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ErrorSupport_Segment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ErrorSupport_Segment>) {
        __Cr___split_buffer_03b59::<ErrorSupport_Segment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EnvelopeEncoder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EnvelopeEncoder>) {
        __Cr___split_buffer_03b59::<EnvelopeEncoder>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut State>) {
        __Cr___split_buffer_1b0b7::<*mut State>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EntryMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EntryMirror>) {
        __Cr___split_buffer_03b59::<EntryMirror>::__Cr_dtor_77bd0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DisassemblyChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DisassemblyChunk>) {
        __Cr___split_buffer_03b59::<DisassemblyChunk>::__Cr_dtor_ede4e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InternalPropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InternalPropertyMirror>) {
        __Cr___split_buffer_03b59::<InternalPropertyMirror>::__Cr_dtor_9a886(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PrivatePropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PrivatePropertyMirror>) {
        __Cr___split_buffer_03b59::<PrivatePropertyMirror>::__Cr_dtor_8db88(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PropertyMirror>) {
        __Cr___split_buffer_03b59::<PropertyMirror>::__Cr_dtor_f135a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<String16>) {
        __Cr___split_buffer_03b59::<String16>::__Cr_dtor_7ea6f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut V8DebuggerAgentImpl_CachedScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut V8DebuggerAgentImpl_CachedScript>) {
        __Cr___split_buffer_1b0b7::<*mut V8DebuggerAgentImpl_CachedScript>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>) {
        __Cr___split_buffer_03b59::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor>) {
        __Cr___split_buffer_03b59::<V8ProfilerAgentImpl_ProfileDescriptor>::__Cr_dtor_a9ac9(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<V8StackFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<V8StackFrame>) {
        __Cr___split_buffer_03b59::<V8StackFrame>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<V8StackTraceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<V8StackTraceId>) {
        __Cr___split_buffer_03b59::<V8StackTraceId>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ValueParserHandler_ContainerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>) {
        __Cr___split_buffer_03b59::<ValueParserHandler_ContainerState>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut DictionaryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut DictionaryValue>) {
        __Cr___split_buffer_03b59::<*mut DictionaryValue>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___split_buffer_03b59<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>,
    ) {
        __Cr___split_buffer_03b59::<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut rt::c_void>) {
        __Cr___split_buffer_03b59::<*mut rt::c_void>::__Cr_dtor_ac4b1(this)
    }
}

impl __Cr___split_buffer_03b59<StackTraceDebugDetails> {
    #[inline]
    pub unsafe fn __Cr_clear_9898c(this: *mut Self) {
        Self::__destruct_at_end_StackTraceDebugDetails_ptr(
            this,
            __split_buffer_size_layout_7df4::begin(this as *mut __split_buffer_size_layout_7df4),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_StackTraceDebugDetails_ptr(
        this: *mut Self,
        __new_last: *mut StackTraceDebugDetails,
    ) {
        Self::__destruct_at_end_StackTraceDebugDetails_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_StackTraceDebugDetails_ptr_false_type(
        this: *mut Self,
        __new_last: *mut StackTraceDebugDetails,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7df4::end(this as *mut __split_buffer_size_layout_7df4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<StackTraceDebugDetails>>::destroy_StackTraceDebugDetails_0(
                *__split_buffer_size_layout_7df4::__get_allocator(this as *mut __split_buffer_size_layout_7df4),
                end,
            );
        }
        __split_buffer_size_layout_7df4::__set_sentinel(this as *mut __split_buffer_size_layout_7df4, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_455e5(this: *mut Self) {
        Self::__Cr_clear_9898c(this);
        if !__split_buffer_size_layout_7df4::__front_cap(this as *mut __split_buffer_size_layout_7df4).is_null() {
            allocator_traits::<allocator<StackTraceDebugDetails>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7df4::__get_allocator(this as *mut __split_buffer_size_layout_7df4),
                __split_buffer_size_layout_7df4::__front_cap(this as *mut __split_buffer_size_layout_7df4),
                __split_buffer_size_layout_7df4::capacity(this as *const __split_buffer_size_layout_7df4),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<HeapStatistics_PageStatistics> {
    #[inline]
    pub unsafe fn __Cr_clear_3f7c6(this: *mut Self) {
        Self::__destruct_at_end_PageStatistics_ptr(
            this,
            __split_buffer_size_layout_3d76::begin(this as *mut __split_buffer_size_layout_3d76),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PageStatistics_ptr(
        this: *mut Self,
        __new_last: *mut HeapStatistics_PageStatistics,
    ) {
        Self::__destruct_at_end_PageStatistics_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PageStatistics_ptr_false_type(
        this: *mut Self,
        __new_last: *mut HeapStatistics_PageStatistics,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3d76::end(this as *mut __split_buffer_size_layout_3d76);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::destroy_PageStatistics_0(
                *__split_buffer_size_layout_3d76::__get_allocator(this as *mut __split_buffer_size_layout_3d76),
                end,
            );
        }
        __split_buffer_size_layout_3d76::__set_sentinel(this as *mut __split_buffer_size_layout_3d76, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_919df(this: *mut Self) {
        Self::__Cr_clear_3f7c6(this);
        if !__split_buffer_size_layout_3d76::__front_cap(this as *mut __split_buffer_size_layout_3d76).is_null() {
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3d76::__get_allocator(this as *mut __split_buffer_size_layout_3d76),
                __split_buffer_size_layout_3d76::__front_cap(this as *mut __split_buffer_size_layout_3d76),
                __split_buffer_size_layout_3d76::capacity(this as *const __split_buffer_size_layout_3d76),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics> {
    #[inline]
    pub unsafe fn __Cr_clear_7b620(this: *mut Self) {
        Self::__destruct_at_end_SpaceStatistics_ptr(
            this,
            __split_buffer_size_layout_0e92::begin(this as *mut __split_buffer_size_layout_0e92),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SpaceStatistics_ptr(
        this: *mut Self,
        __new_last: *mut HeapStatistics_SpaceStatistics,
    ) {
        Self::__destruct_at_end_SpaceStatistics_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SpaceStatistics_ptr_false_type(
        this: *mut Self,
        __new_last: *mut HeapStatistics_SpaceStatistics,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0e92::end(this as *mut __split_buffer_size_layout_0e92);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::destroy_SpaceStatistics_0(
                *__split_buffer_size_layout_0e92::__get_allocator(this as *mut __split_buffer_size_layout_0e92),
                end,
            );
        }
        __split_buffer_size_layout_0e92::__set_sentinel(this as *mut __split_buffer_size_layout_0e92, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ce23f(this: *mut Self) {
        Self::__Cr_clear_7b620(this);
        if !__split_buffer_size_layout_0e92::__front_cap(this as *mut __split_buffer_size_layout_0e92).is_null() {
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0e92::__get_allocator(this as *mut __split_buffer_size_layout_0e92),
                __split_buffer_size_layout_0e92::__front_cap(this as *mut __split_buffer_size_layout_0e92),
                __split_buffer_size_layout_0e92::capacity(this as *const __split_buffer_size_layout_0e92),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<SweepingState_SweptPageState> {
    #[inline]
    pub unsafe fn __Cr_clear_ea5b1(this: *mut Self) {
        Self::__destruct_at_end_SweptPageState_ptr(
            this,
            __split_buffer_size_layout_33ce::begin(this as *mut __split_buffer_size_layout_33ce),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SweptPageState_ptr(this: *mut Self, __new_last: *mut SweepingState_SweptPageState) {
        Self::__destruct_at_end_SweptPageState_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SweptPageState_ptr_false_type(
        this: *mut Self,
        __new_last: *mut SweepingState_SweptPageState,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_33ce::end(this as *mut __split_buffer_size_layout_33ce);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<SweepingState_SweptPageState>>::destroy_SweptPageState_0(
                *__split_buffer_size_layout_33ce::__get_allocator(this as *mut __split_buffer_size_layout_33ce),
                end,
            );
        }
        __split_buffer_size_layout_33ce::__set_sentinel(this as *mut __split_buffer_size_layout_33ce, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b6b3f(this: *mut Self) {
        Self::__Cr_clear_ea5b1(this);
        if !__split_buffer_size_layout_33ce::__front_cap(this as *mut __split_buffer_size_layout_33ce).is_null() {
            allocator_traits::<allocator<SweepingState_SweptPageState>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_33ce::__get_allocator(this as *mut __split_buffer_size_layout_33ce),
                __split_buffer_size_layout_33ce::__front_cap(this as *mut __split_buffer_size_layout_33ce),
                __split_buffer_size_layout_33ce::capacity(this as *const __split_buffer_size_layout_33ce),
            );
        }
    }
}

impl __split_buffer_Local_fcd1 {
    #[inline]
    pub unsafe fn __Cr_clear_be578(this: *mut Self) {
        Self::__destruct_at_end_Local_ptr(
            this,
            __split_buffer_size_layout_e476::begin(this as *mut __split_buffer_size_layout_e476),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Local_ptr(this: *mut Self, __new_last: *mut Worklist_Local<Tagged_HeapObject, 64>) {
        Self::__destruct_at_end_Local_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Local_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Worklist_Local<Tagged_HeapObject, 64>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e476::end(this as *mut __split_buffer_size_layout_e476);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_Local>::destroy_Local_0(
                *__split_buffer_size_layout_e476::__get_allocator(this as *mut __split_buffer_size_layout_e476),
                end,
            );
        }
        __split_buffer_size_layout_e476::__set_sentinel(this as *mut __split_buffer_size_layout_e476, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f47d5(this: *mut Self) {
        Self::__Cr_clear_be578(this);
        if !__split_buffer_size_layout_e476::__front_cap(this as *mut __split_buffer_size_layout_e476).is_null() {
            allocator_traits::<allocator_Local>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e476::__get_allocator(this as *mut __split_buffer_size_layout_e476),
                __split_buffer_size_layout_e476::__front_cap(this as *mut __split_buffer_size_layout_e476),
                __split_buffer_size_layout_e476::capacity(this as *const __split_buffer_size_layout_e476),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Locale> {
    #[inline]
    pub unsafe fn __Cr_clear_2440d(this: *mut Self) {
        Self::__destruct_at_end_Locale_ptr(
            this,
            __split_buffer_size_layout_e656::begin(this as *mut __split_buffer_size_layout_e656),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Locale_ptr(this: *mut Self, __new_last: *mut Locale) {
        Self::__destruct_at_end_Locale_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Locale_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Locale,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e656::end(this as *mut __split_buffer_size_layout_e656);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Locale>>::destroy_Locale_0(
                *__split_buffer_size_layout_e656::__get_allocator(this as *mut __split_buffer_size_layout_e656),
                end,
            );
        }
        __split_buffer_size_layout_e656::__set_sentinel(this as *mut __split_buffer_size_layout_e656, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d2f0(this: *mut Self) {
        Self::__Cr_clear_2440d(this);
        if !__split_buffer_size_layout_e656::__front_cap(this as *mut __split_buffer_size_layout_e656).is_null() {
            allocator_traits::<allocator<Locale>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e656::__get_allocator(this as *mut __split_buffer_size_layout_e656),
                __split_buffer_size_layout_e656::__front_cap(this as *mut __split_buffer_size_layout_e656),
                __split_buffer_size_layout_e656::capacity(this as *const __split_buffer_size_layout_e656),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<UnicodeString> {
    #[inline]
    pub unsafe fn __Cr_clear_6d534(this: *mut Self) {
        Self::__destruct_at_end_UnicodeString_ptr(
            this,
            __split_buffer_size_layout_4c94::begin(this as *mut __split_buffer_size_layout_4c94),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UnicodeString_ptr(this: *mut Self, __new_last: *mut UnicodeString) {
        Self::__destruct_at_end_UnicodeString_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UnicodeString_ptr_false_type(
        this: *mut Self,
        __new_last: *mut UnicodeString,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4c94::end(this as *mut __split_buffer_size_layout_4c94);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<UnicodeString>>::destroy_UnicodeString_0(
                *__split_buffer_size_layout_4c94::__get_allocator(this as *mut __split_buffer_size_layout_4c94),
                end,
            );
        }
        __split_buffer_size_layout_4c94::__set_sentinel(this as *mut __split_buffer_size_layout_4c94, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c686c(this: *mut Self) {
        Self::__Cr_clear_6d534(this);
        if !__split_buffer_size_layout_4c94::__front_cap(this as *mut __split_buffer_size_layout_4c94).is_null() {
            allocator_traits::<allocator<UnicodeString>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4c94::__get_allocator(this as *mut __split_buffer_size_layout_4c94),
                __split_buffer_size_layout_4c94::__front_cap(this as *mut __split_buffer_size_layout_4c94),
                __split_buffer_size_layout_4c94::capacity(this as *const __split_buffer_size_layout_4c94),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__state_i8> {
    #[inline]
    pub unsafe fn __Cr_clear_f5a49(this: *mut Self) {
        Self::__destruct_at_end___state_i8_ptr(
            this,
            __split_buffer_size_layout_f6fb::begin(this as *mut __split_buffer_size_layout_f6fb),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end___state_i8_ptr(this: *mut Self, __new_last: *mut __state_i8) {
        Self::__destruct_at_end___state_i8_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end___state_i8_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __state_i8,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_f6fb::end(this as *mut __split_buffer_size_layout_f6fb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(
                *__split_buffer_size_layout_f6fb::__get_allocator(this as *mut __split_buffer_size_layout_f6fb),
                end,
            );
        }
        __split_buffer_size_layout_f6fb::__set_sentinel(this as *mut __split_buffer_size_layout_f6fb, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_51758(this: *mut Self) {
        Self::__Cr_clear_f5a49(this);
        if !__split_buffer_size_layout_f6fb::__front_cap(this as *mut __split_buffer_size_layout_f6fb).is_null() {
            allocator_traits::<allocator<__state_i8>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_f6fb::__get_allocator(this as *mut __split_buffer_size_layout_f6fb),
                __split_buffer_size_layout_f6fb::__front_cap(this as *mut __split_buffer_size_layout_f6fb),
                __split_buffer_size_layout_f6fb::capacity(this as *const __split_buffer_size_layout_f6fb),
            );
        }
    }
}

impl __split_buffer_abb0 {
    #[inline]
    pub unsafe fn __Cr_clear_be0bc(this: *mut Self) {
        Self::__destruct_at_end_pair_i32_String16_ptr(
            this,
            __split_buffer_size_layout_9778::begin(this as *mut __split_buffer_size_layout_9778),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_i32_String16_ptr(this: *mut Self, __new_last: *mut pair<i32, String16>) {
        Self::__destruct_at_end_pair_i32_String16_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_i32_String16_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair<i32, String16>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9778::end(this as *mut __split_buffer_size_layout_9778);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_pair_i32_String16>::__Cr_destroy_T_T_372_e8af5(
                *__split_buffer_size_layout_9778::__get_allocator(this as *mut __split_buffer_size_layout_9778),
                end,
            );
        }
        __split_buffer_size_layout_9778::__set_sentinel(this as *mut __split_buffer_size_layout_9778, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4f971(this: *mut Self) {
        Self::__Cr_clear_be0bc(this);
        if !__split_buffer_size_layout_9778::__front_cap(this as *mut __split_buffer_size_layout_9778).is_null() {
            allocator_traits::<allocator_pair_i32_String16>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9778::__get_allocator(this as *mut __split_buffer_size_layout_9778),
                __split_buffer_size_layout_9778::__front_cap(this as *mut __split_buffer_size_layout_9778),
                __split_buffer_size_layout_9778::capacity(this as *const __split_buffer_size_layout_9778),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_9527> {
    #[inline]
    pub unsafe fn __Cr_clear_2e8b0(this: *mut Self) {
        Self::__destruct_at_end_pair_9527_ptr(
            this,
            __split_buffer_size_layout_3e0c::begin(this as *mut __split_buffer_size_layout_3e0c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_9527_ptr(this: *mut Self, __new_last: *mut pair_9527) {
        Self::__destruct_at_end_pair_9527_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_9527_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_9527,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3e0c::end(this as *mut __split_buffer_size_layout_3e0c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_9527>>::destroy_1cc2(
                *__split_buffer_size_layout_3e0c::__get_allocator(this as *mut __split_buffer_size_layout_3e0c),
                end,
            );
        }
        __split_buffer_size_layout_3e0c::__set_sentinel(this as *mut __split_buffer_size_layout_3e0c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_316c5(this: *mut Self) {
        Self::__Cr_clear_2e8b0(this);
        if !__split_buffer_size_layout_3e0c::__front_cap(this as *mut __split_buffer_size_layout_3e0c).is_null() {
            allocator_traits::<allocator<pair_9527>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3e0c::__get_allocator(this as *mut __split_buffer_size_layout_3e0c),
                __split_buffer_size_layout_3e0c::__front_cap(this as *mut __split_buffer_size_layout_3e0c),
                __split_buffer_size_layout_3e0c::capacity(this as *const __split_buffer_size_layout_3e0c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool> {
    #[inline]
    pub unsafe fn __Cr_clear_6fce0(this: *mut Self) {
        Self::__destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr(
            this,
            __split_buffer_size_layout_9c90::begin(this as *mut __split_buffer_size_layout_9c90),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr(
        this: *mut Self,
        __new_last: *mut pair_shared_ptr_NativeModule_bool,
    ) {
        Self::__destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr_false_typ(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr_false_typ(
        this: *mut Self,
        __new_last: *mut pair_shared_ptr_NativeModule_bool,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9c90::end(this as *mut __split_buffer_size_layout_9c90);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::destroy_99b9(
                *__split_buffer_size_layout_9c90::__get_allocator(this as *mut __split_buffer_size_layout_9c90),
                end,
            );
        }
        __split_buffer_size_layout_9c90::__set_sentinel(this as *mut __split_buffer_size_layout_9c90, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6a12e(this: *mut Self) {
        Self::__Cr_clear_6fce0(this);
        if !__split_buffer_size_layout_9c90::__front_cap(this as *mut __split_buffer_size_layout_9c90).is_null() {
            allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9c90::__get_allocator(this as *mut __split_buffer_size_layout_9c90),
                __split_buffer_size_layout_9c90::__front_cap(this as *mut __split_buffer_size_layout_9c90),
                __split_buffer_size_layout_9c90::capacity(this as *const __split_buffer_size_layout_9c90),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_span_const_u8_f2cd> {
    #[inline]
    pub unsafe fn __Cr_clear_6695c(this: *mut Self) {
        Self::__destruct_at_end_pair_span_const_u8_f2cd_ptr(
            this,
            __split_buffer_size_layout_c8dc::begin(this as *mut __split_buffer_size_layout_c8dc),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_span_const_u8_f2cd_ptr(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_f2cd,
    ) {
        Self::__destruct_at_end_pair_span_const_u8_f2cd_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_3c54(
        this: *mut Self,
        __first: move_iterator<*mut pair_span_const_u8_f2cd>,
        __last: move_iterator<*mut pair_span_const_u8_f2cd>,
    ) {
        Self::__construct_at_end_with_size_a58d(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<pair_span_const_u8_f2cd>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_a58d(
        this: *mut Self,
        mut __first: move_iterator<*mut pair_span_const_u8_f2cd>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_e2b7__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_c8dc::end(this as *mut __split_buffer_size_layout_c8dc),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_construct_T_T_T_361_f184f(
                *__split_buffer_size_layout_c8dc::__get_allocator(this as *mut __split_buffer_size_layout_c8dc),
                tx.__pos_,
                move_iterator::<*mut pair_span_const_u8_f2cd>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_span_const_u8_f2cd_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_f2cd,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c8dc::end(this as *mut __split_buffer_size_layout_c8dc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_span_const_u8_f2cd>>::destroy_1010(
                *__split_buffer_size_layout_c8dc::__get_allocator(this as *mut __split_buffer_size_layout_c8dc),
                end,
            );
        }
        __split_buffer_size_layout_c8dc::__set_sentinel(this as *mut __split_buffer_size_layout_c8dc, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fa916(this: *mut Self) {
        Self::__Cr_clear_6695c(this);
        if !__split_buffer_size_layout_c8dc::__front_cap(this as *mut __split_buffer_size_layout_c8dc).is_null() {
            allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c8dc::__get_allocator(this as *mut __split_buffer_size_layout_c8dc),
                __split_buffer_size_layout_c8dc::__front_cap(this as *mut __split_buffer_size_layout_c8dc),
                __split_buffer_size_layout_c8dc::capacity(this as *const __split_buffer_size_layout_c8dc),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_89de(this: *mut Self, __args: *mut pair_span_const_u8_f2cd) {
        let mut end = __split_buffer_size_layout_c8dc::end(this as *mut __split_buffer_size_layout_c8dc);
        if __split_buffer_size_layout_c8dc::__back_spare(this as *const __split_buffer_size_layout_c8dc) == 0 {
            if __split_buffer_size_layout_c8dc::__front_spare(this as *const __split_buffer_size_layout_c8dc) > 0 {
                let mut d =
                    __split_buffer_size_layout_c8dc::__front_spare(this as *const __split_buffer_size_layout_c8dc)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__3fea(
                    __split_buffer_size_layout_c8dc::begin(this as *mut __split_buffer_size_layout_c8dc),
                    end,
                    __split_buffer_size_layout_c8dc::begin(this as *mut __split_buffer_size_layout_c8dc)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_c8dc::__set_valid_range(
                    this as *mut __split_buffer_size_layout_c8dc,
                    __split_buffer_size_layout_c8dc::begin(this as *mut __split_buffer_size_layout_c8dc)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_c8dc::capacity(
                        this as *const __split_buffer_size_layout_c8dc,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_c8dc::__get_allocator(this as *mut __split_buffer_size_layout_c8dc),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_3c54(
                    t,
                    move_iterator::<*mut pair_span_const_u8_f2cd>::new(__split_buffer_size_layout_c8dc::begin(
                        this as *mut __split_buffer_size_layout_c8dc,
                    )),
                    move_iterator::<*mut pair_span_const_u8_f2cd>::new(end),
                );
                __split_buffer_size_layout_c8dc::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_c8dc,
                    t as *mut __split_buffer_size_layout_c8dc,
                );
            }
        }
        allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_construct_T_T_T_361_f184f(
            *__split_buffer_size_layout_c8dc::__get_allocator(this as *mut __split_buffer_size_layout_c8dc),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c8dc::__set_sentinel(this as *mut __split_buffer_size_layout_c8dc, end);
    }
}

impl __Cr___split_buffer_03b59<pair_u32_CallTargetVector> {
    #[inline]
    pub unsafe fn __Cr_clear_52512(this: *mut Self) {
        Self::__destruct_at_end_pair_u32_CallTargetVector_ptr(
            this,
            __split_buffer_size_layout_ddd7::begin(this as *mut __split_buffer_size_layout_ddd7),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_u32_CallTargetVector_ptr(
        this: *mut Self,
        __new_last: *mut pair_u32_CallTargetVector,
    ) {
        Self::__destruct_at_end_pair_u32_CallTargetVector_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_u32_CallTargetVector_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_u32_CallTargetVector,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ddd7::end(this as *mut __split_buffer_size_layout_ddd7);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::__Cr_destroy_T_T_372_7636b::<u32, CallTarget, 4>(
                *__split_buffer_size_layout_ddd7::__get_allocator(this as *mut __split_buffer_size_layout_ddd7),
                end,
            );
        }
        __split_buffer_size_layout_ddd7::__set_sentinel(this as *mut __split_buffer_size_layout_ddd7, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3c4b7(this: *mut Self) {
        Self::__Cr_clear_52512(this);
        if !__split_buffer_size_layout_ddd7::__front_cap(this as *mut __split_buffer_size_layout_ddd7).is_null() {
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ddd7::__get_allocator(this as *mut __split_buffer_size_layout_ddd7),
                __split_buffer_size_layout_ddd7::__front_cap(this as *mut __split_buffer_size_layout_ddd7),
                __split_buffer_size_layout_ddd7::capacity(this as *const __split_buffer_size_layout_ddd7),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr> {
    #[inline]
    pub unsafe fn __Cr_clear_a3bf5(this: *mut Self) {
        Self::__destruct_at_end_pair_Global_Context_const_i8_ptr_ptr(
            this,
            __split_buffer_size_layout_cd2b::begin(this as *mut __split_buffer_size_layout_cd2b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_Global_Context_const_i8_ptr_ptr(
        this: *mut Self,
        __new_last: *mut pair_Global_Context_const_i8_ptr,
    ) {
        Self::__destruct_at_end_pair_Global_Context_const_i8_ptr_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_Global_Context_const_i8_ptr_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_Global_Context_const_i8_ptr,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cd2b::end(this as *mut __split_buffer_size_layout_cd2b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::destroy_f992(
                *__split_buffer_size_layout_cd2b::__get_allocator(this as *mut __split_buffer_size_layout_cd2b),
                end,
            );
        }
        __split_buffer_size_layout_cd2b::__set_sentinel(this as *mut __split_buffer_size_layout_cd2b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_33378(this: *mut Self) {
        Self::__Cr_clear_a3bf5(this);
        if !__split_buffer_size_layout_cd2b::__front_cap(this as *mut __split_buffer_size_layout_cd2b).is_null() {
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cd2b::__get_allocator(this as *mut __split_buffer_size_layout_cd2b),
                __split_buffer_size_layout_cd2b::__front_cap(this as *mut __split_buffer_size_layout_cd2b),
                __split_buffer_size_layout_cd2b::capacity(this as *const __split_buffer_size_layout_cd2b),
            );
        }
    }
}

impl __split_buffer_42a7 {
    #[inline]
    pub unsafe fn __Cr_clear_1d496(this: *mut Self) {
        Self::__destruct_at_end_pair_String16_5977_ptr(
            this,
            __split_buffer_size_layout_4203::begin(this as *mut __split_buffer_size_layout_4203),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_String16_5977_ptr(
        this: *mut Self,
        __new_last: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) {
        Self::__destruct_at_end_pair_String16_5977_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_String16_5977_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair<String16, unique_ptr_DictionaryValue>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4203::end(this as *mut __split_buffer_size_layout_4203);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_772a>::destroy_7ecc(
                *__split_buffer_size_layout_4203::__get_allocator(this as *mut __split_buffer_size_layout_4203),
                end,
            );
        }
        __split_buffer_size_layout_4203::__set_sentinel(this as *mut __split_buffer_size_layout_4203, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_04977(this: *mut Self) {
        Self::__Cr_clear_1d496(this);
        if !__split_buffer_size_layout_4203::__front_cap(this as *mut __split_buffer_size_layout_4203).is_null() {
            allocator_traits::<allocator_772a>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4203::__get_allocator(this as *mut __split_buffer_size_layout_4203),
                __split_buffer_size_layout_4203::__front_cap(this as *mut __split_buffer_size_layout_4203),
                __split_buffer_size_layout_4203::capacity(this as *const __split_buffer_size_layout_4203),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_BaseSpace> {
    #[inline]
    pub unsafe fn __Cr_clear_b2f8b(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_BaseSpace_ptr(
            this,
            __split_buffer_size_layout_3411::begin(this as *mut __split_buffer_size_layout_3411),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BaseSpace_ptr(this: *mut Self, __new_last: *mut unique_ptr_BaseSpace) {
        Self::__destruct_at_end_unique_ptr_BaseSpace_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BaseSpace_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_BaseSpace,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3411::end(this as *mut __split_buffer_size_layout_3411);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_BaseSpace>>::destroy_unique_ptr_BaseSpace_0(
                *__split_buffer_size_layout_3411::__get_allocator(this as *mut __split_buffer_size_layout_3411),
                end,
            );
        }
        __split_buffer_size_layout_3411::__set_sentinel(this as *mut __split_buffer_size_layout_3411, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_02ff5(this: *mut Self) {
        Self::__Cr_clear_b2f8b(this);
        if !__split_buffer_size_layout_3411::__front_cap(this as *mut __split_buffer_size_layout_3411).is_null() {
            allocator_traits::<allocator<unique_ptr_BaseSpace>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3411::__get_allocator(this as *mut __split_buffer_size_layout_3411),
                __split_buffer_size_layout_3411::__front_cap(this as *mut __split_buffer_size_layout_3411),
                __split_buffer_size_layout_3411::capacity(this as *const __split_buffer_size_layout_3411),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Node> {
    #[inline]
    pub unsafe fn __Cr_clear_c9deb(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Node_ptr(
            this,
            __split_buffer_size_layout_e634::begin(this as *mut __split_buffer_size_layout_e634),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Node_ptr(this: *mut Self, __new_last: *mut unique_ptr_Node) {
        Self::__destruct_at_end_unique_ptr_Node_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Node_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Node,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e634::end(this as *mut __split_buffer_size_layout_e634);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Node>>::destroy_unique_ptr_Node_0(
                *__split_buffer_size_layout_e634::__get_allocator(this as *mut __split_buffer_size_layout_e634),
                end,
            );
        }
        __split_buffer_size_layout_e634::__set_sentinel(this as *mut __split_buffer_size_layout_e634, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5e519(this: *mut Self) {
        Self::__Cr_clear_c9deb(this);
        if !__split_buffer_size_layout_e634::__front_cap(this as *mut __split_buffer_size_layout_e634).is_null() {
            allocator_traits::<allocator<unique_ptr_Node>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e634::__get_allocator(this as *mut __split_buffer_size_layout_e634),
                __split_buffer_size_layout_e634::__front_cap(this as *mut __split_buffer_size_layout_e634),
                __split_buffer_size_layout_e634::capacity(this as *const __split_buffer_size_layout_e634),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn __Cr_clear_64182(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Task_ptr(
            this,
            __split_buffer_size_layout_d05c::begin(this as *mut __split_buffer_size_layout_d05c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Task_ptr(this: *mut Self, __new_last: *mut __Cr_unique_ptr_Task_abff1) {
        Self::__destruct_at_end_unique_ptr_Task_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_3bd0(
        this: *mut Self,
        mut __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_d05c::end(this as *mut __split_buffer_size_layout_d05c),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_construct_T_T_T_361_827cb::<Task>(
                *__split_buffer_size_layout_d05c::__get_allocator(this as *mut __split_buffer_size_layout_d05c),
                tx.__pos_,
                move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_deref_const_9ff97(
                    &raw const __first,
                ),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_inc_ce03f(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Task_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Task_abff1,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d05c::end(this as *mut __split_buffer_size_layout_d05c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::destroy_unique_ptr_Task_0(
                *__split_buffer_size_layout_d05c::__get_allocator(this as *mut __split_buffer_size_layout_d05c),
                end,
            );
        }
        __split_buffer_size_layout_d05c::__set_sentinel(this as *mut __split_buffer_size_layout_d05c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_12c55(this: *mut Self) {
        Self::__Cr_clear_64182(this);
        if !__split_buffer_size_layout_d05c::__front_cap(this as *mut __split_buffer_size_layout_d05c).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d05c::__get_allocator(this as *mut __split_buffer_size_layout_d05c),
                __split_buffer_size_layout_d05c::__front_cap(this as *mut __split_buffer_size_layout_d05c),
                __split_buffer_size_layout_d05c::capacity(this as *const __split_buffer_size_layout_d05c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ParallelItem> {
    #[inline]
    pub unsafe fn __Cr_clear_b5917(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ParallelItem_ptr(
            this,
            __split_buffer_size_layout_5af1::begin(this as *mut __split_buffer_size_layout_5af1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ParallelItem_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ParallelItem,
    ) {
        Self::__destruct_at_end_unique_ptr_ParallelItem_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ParallelItem_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ParallelItem,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5af1::end(this as *mut __split_buffer_size_layout_5af1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ParallelItem>>::destroy_unique_ptr_ParallelItem_0(
                *__split_buffer_size_layout_5af1::__get_allocator(this as *mut __split_buffer_size_layout_5af1),
                end,
            );
        }
        __split_buffer_size_layout_5af1::__set_sentinel(this as *mut __split_buffer_size_layout_5af1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e1d5f(this: *mut Self) {
        Self::__Cr_clear_b5917(this);
        if !__split_buffer_size_layout_5af1::__front_cap(this as *mut __split_buffer_size_layout_5af1).is_null() {
            allocator_traits::<allocator<unique_ptr_ParallelItem>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5af1::__get_allocator(this as *mut __split_buffer_size_layout_5af1),
                __split_buffer_size_layout_5af1::__front_cap(this as *mut __split_buffer_size_layout_5af1),
                __split_buffer_size_layout_5af1::capacity(this as *const __split_buffer_size_layout_5af1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_TaskState> {
    #[inline]
    pub unsafe fn __Cr_clear_e3d50(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_TaskState_ptr(
            this,
            __split_buffer_size_layout_c992::begin(this as *mut __split_buffer_size_layout_c992),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TaskState_ptr(this: *mut Self, __new_last: *mut unique_ptr_TaskState) {
        Self::__destruct_at_end_unique_ptr_TaskState_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TaskState_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_TaskState,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c992::end(this as *mut __split_buffer_size_layout_c992);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_TaskState>>::destroy_unique_ptr_TaskState_0(
                *__split_buffer_size_layout_c992::__get_allocator(this as *mut __split_buffer_size_layout_c992),
                end,
            );
        }
        __split_buffer_size_layout_c992::__set_sentinel(this as *mut __split_buffer_size_layout_c992, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c850b(this: *mut Self) {
        Self::__Cr_clear_e3d50(this);
        if !__split_buffer_size_layout_c992::__front_cap(this as *mut __split_buffer_size_layout_c992).is_null() {
            allocator_traits::<allocator<unique_ptr_TaskState>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c992::__get_allocator(this as *mut __split_buffer_size_layout_c992),
                __split_buffer_size_layout_c992::__front_cap(this as *mut __split_buffer_size_layout_c992),
                __split_buffer_size_layout_c992::capacity(this as *const __split_buffer_size_layout_c992),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CpuProfile> {
    #[inline]
    pub unsafe fn __Cr_clear_e6e8f(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CpuProfile_ptr(
            this,
            __split_buffer_size_layout_309d::begin(this as *mut __split_buffer_size_layout_309d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CpuProfile_ptr(this: *mut Self, __new_last: *mut unique_ptr_CpuProfile) {
        Self::__destruct_at_end_unique_ptr_CpuProfile_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CpuProfile_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CpuProfile,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_309d::end(this as *mut __split_buffer_size_layout_309d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CpuProfile>>::destroy_unique_ptr_CpuProfile_0(
                *__split_buffer_size_layout_309d::__get_allocator(this as *mut __split_buffer_size_layout_309d),
                end,
            );
        }
        __split_buffer_size_layout_309d::__set_sentinel(this as *mut __split_buffer_size_layout_309d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4fe81(this: *mut Self) {
        Self::__Cr_clear_e6e8f(this);
        if !__split_buffer_size_layout_309d::__front_cap(this as *mut __split_buffer_size_layout_309d).is_null() {
            allocator_traits::<allocator<unique_ptr_CpuProfile>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_309d::__get_allocator(this as *mut __split_buffer_size_layout_309d),
                __split_buffer_size_layout_309d::__front_cap(this as *mut __split_buffer_size_layout_309d),
                __split_buffer_size_layout_309d::capacity(this as *const __split_buffer_size_layout_309d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Evacuator> {
    #[inline]
    pub unsafe fn __Cr_clear_7587b(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Evacuator_ptr(
            this,
            __split_buffer_size_layout_9903::begin(this as *mut __split_buffer_size_layout_9903),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Evacuator_ptr(this: *mut Self, __new_last: *mut unique_ptr_Evacuator) {
        Self::__destruct_at_end_unique_ptr_Evacuator_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Evacuator_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Evacuator,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9903::end(this as *mut __split_buffer_size_layout_9903);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Evacuator>>::destroy_unique_ptr_Evacuator_0(
                *__split_buffer_size_layout_9903::__get_allocator(this as *mut __split_buffer_size_layout_9903),
                end,
            );
        }
        __split_buffer_size_layout_9903::__set_sentinel(this as *mut __split_buffer_size_layout_9903, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_171c0(this: *mut Self) {
        Self::__Cr_clear_7587b(this);
        if !__split_buffer_size_layout_9903::__front_cap(this as *mut __split_buffer_size_layout_9903).is_null() {
            allocator_traits::<allocator<unique_ptr_Evacuator>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9903::__get_allocator(this as *mut __split_buffer_size_layout_9903),
                __split_buffer_size_layout_9903::__front_cap(this as *mut __split_buffer_size_layout_9903),
                __split_buffer_size_layout_9903::capacity(this as *const __split_buffer_size_layout_9903),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_HeapSnapshot> {
    #[inline]
    pub unsafe fn __Cr_clear_39f57(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_HeapSnapshot_ptr(
            this,
            __split_buffer_size_layout_7091::begin(this as *mut __split_buffer_size_layout_7091),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_HeapSnapshot_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_HeapSnapshot,
    ) {
        Self::__destruct_at_end_unique_ptr_HeapSnapshot_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_HeapSnapshot_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_HeapSnapshot,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7091::end(this as *mut __split_buffer_size_layout_7091);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_HeapSnapshot>>::destroy_unique_ptr_HeapSnapshot_0(
                *__split_buffer_size_layout_7091::__get_allocator(this as *mut __split_buffer_size_layout_7091),
                end,
            );
        }
        __split_buffer_size_layout_7091::__set_sentinel(this as *mut __split_buffer_size_layout_7091, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5a944(this: *mut Self) {
        Self::__Cr_clear_39f57(this);
        if !__split_buffer_size_layout_7091::__front_cap(this as *mut __split_buffer_size_layout_7091).is_null() {
            allocator_traits::<allocator<unique_ptr_HeapSnapshot>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7091::__get_allocator(this as *mut __split_buffer_size_layout_7091),
                __split_buffer_size_layout_7091::__front_cap(this as *mut __split_buffer_size_layout_7091),
                __split_buffer_size_layout_7091::capacity(this as *const __split_buffer_size_layout_7091),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Scavenger> {
    #[inline]
    pub unsafe fn __Cr_clear_e8c26(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Scavenger_ptr(
            this,
            __split_buffer_size_layout_1fb6::begin(this as *mut __split_buffer_size_layout_1fb6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Scavenger_ptr(this: *mut Self, __new_last: *mut unique_ptr_Scavenger) {
        Self::__destruct_at_end_unique_ptr_Scavenger_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Scavenger_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Scavenger,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1fb6::end(this as *mut __split_buffer_size_layout_1fb6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Scavenger>>::destroy_unique_ptr_Scavenger_0(
                *__split_buffer_size_layout_1fb6::__get_allocator(this as *mut __split_buffer_size_layout_1fb6),
                end,
            );
        }
        __split_buffer_size_layout_1fb6::__set_sentinel(this as *mut __split_buffer_size_layout_1fb6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c6b13(this: *mut Self) {
        Self::__Cr_clear_e8c26(this);
        if !__split_buffer_size_layout_1fb6::__front_cap(this as *mut __split_buffer_size_layout_1fb6).is_null() {
            allocator_traits::<allocator<unique_ptr_Scavenger>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1fb6::__get_allocator(this as *mut __split_buffer_size_layout_1fb6),
                __split_buffer_size_layout_1fb6::__front_cap(this as *mut __split_buffer_size_layout_1fb6),
                __split_buffer_size_layout_1fb6::capacity(this as *const __split_buffer_size_layout_1fb6),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_BlockVector> {
    #[inline]
    pub unsafe fn __Cr_clear_94cdd(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_BlockVector_ptr(
            this,
            __split_buffer_size_layout_366c::begin(this as *mut __split_buffer_size_layout_366c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BlockVector_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BlockVector,
    ) {
        Self::__destruct_at_end_unique_ptr_BlockVector_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BlockVector_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_BlockVector,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_366c::end(this as *mut __split_buffer_size_layout_366c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_BlockVector>>::destroy_unique_ptr_BlockVector_0(
                *__split_buffer_size_layout_366c::__get_allocator(this as *mut __split_buffer_size_layout_366c),
                end,
            );
        }
        __split_buffer_size_layout_366c::__set_sentinel(this as *mut __split_buffer_size_layout_366c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cae4a(this: *mut Self) {
        Self::__Cr_clear_94cdd(this);
        if !__split_buffer_size_layout_366c::__front_cap(this as *mut __split_buffer_size_layout_366c).is_null() {
            allocator_traits::<allocator<unique_ptr_BlockVector>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_366c::__get_allocator(this as *mut __split_buffer_size_layout_366c),
                __split_buffer_size_layout_366c::__front_cap(this as *mut __split_buffer_size_layout_366c),
                __split_buffer_size_layout_366c::capacity(this as *const __split_buffer_size_layout_366c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_TurbofanCompilationJob> {
    #[inline]
    pub unsafe fn __Cr_clear_433aa(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr(
            this,
            __split_buffer_size_layout_b18d::begin(this as *mut __split_buffer_size_layout_b18d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TurbofanCompilationJob,
    ) {
        Self::__destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr_false_typ(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr_false_typ(
        this: *mut Self,
        __new_last: *mut unique_ptr_TurbofanCompilationJob,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b18d::end(this as *mut __split_buffer_size_layout_b18d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::destroy_366a(
                *__split_buffer_size_layout_b18d::__get_allocator(this as *mut __split_buffer_size_layout_b18d),
                end,
            );
        }
        __split_buffer_size_layout_b18d::__set_sentinel(this as *mut __split_buffer_size_layout_b18d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_65a8b(this: *mut Self) {
        Self::__Cr_clear_433aa(this);
        if !__split_buffer_size_layout_b18d::__front_cap(this as *mut __split_buffer_size_layout_b18d).is_null() {
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b18d::__get_allocator(this as *mut __split_buffer_size_layout_b18d),
                __split_buffer_size_layout_b18d::__front_cap(this as *mut __split_buffer_size_layout_b18d),
                __split_buffer_size_layout_b18d::capacity(this as *const __split_buffer_size_layout_b18d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_UpdatingItem> {
    #[inline]
    pub unsafe fn __Cr_clear_2459d(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_UpdatingItem_ptr(
            this,
            __split_buffer_size_layout_24d9::begin(this as *mut __split_buffer_size_layout_24d9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_UpdatingItem_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_UpdatingItem,
    ) {
        Self::__destruct_at_end_unique_ptr_UpdatingItem_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_UpdatingItem_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_UpdatingItem,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_24d9::end(this as *mut __split_buffer_size_layout_24d9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_UpdatingItem>>::destroy_unique_ptr_UpdatingItem_0(
                *__split_buffer_size_layout_24d9::__get_allocator(this as *mut __split_buffer_size_layout_24d9),
                end,
            );
        }
        __split_buffer_size_layout_24d9::__set_sentinel(this as *mut __split_buffer_size_layout_24d9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7894c(this: *mut Self) {
        Self::__Cr_clear_2459d(this);
        if !__split_buffer_size_layout_24d9::__front_cap(this as *mut __split_buffer_size_layout_24d9).is_null() {
            allocator_traits::<allocator<unique_ptr_UpdatingItem>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_24d9::__get_allocator(this as *mut __split_buffer_size_layout_24d9),
                __split_buffer_size_layout_24d9::__front_cap(this as *mut __split_buffer_size_layout_24d9),
                __split_buffer_size_layout_24d9::capacity(this as *const __split_buffer_size_layout_24d9),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_QueueImpl> {
    #[inline]
    pub unsafe fn __Cr_clear_1bda9(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_QueueImpl_ptr(
            this,
            __split_buffer_size_layout_c993::begin(this as *mut __split_buffer_size_layout_c993),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_QueueImpl_ptr(this: *mut Self, __new_last: *mut unique_ptr_QueueImpl) {
        Self::__destruct_at_end_unique_ptr_QueueImpl_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_QueueImpl_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_QueueImpl,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c993::end(this as *mut __split_buffer_size_layout_c993);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_QueueImpl>>::destroy_unique_ptr_QueueImpl_0(
                *__split_buffer_size_layout_c993::__get_allocator(this as *mut __split_buffer_size_layout_c993),
                end,
            );
        }
        __split_buffer_size_layout_c993::__set_sentinel(this as *mut __split_buffer_size_layout_c993, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3094d(this: *mut Self) {
        Self::__Cr_clear_1bda9(this);
        if !__split_buffer_size_layout_c993::__front_cap(this as *mut __split_buffer_size_layout_c993).is_null() {
            allocator_traits::<allocator<unique_ptr_QueueImpl>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c993::__get_allocator(this as *mut __split_buffer_size_layout_c993),
                __split_buffer_size_layout_c993::__front_cap(this as *mut __split_buffer_size_layout_c993),
                __split_buffer_size_layout_c993::capacity(this as *const __split_buffer_size_layout_c993),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_AsyncCompileJob> {
    #[inline]
    pub unsafe fn __Cr_clear_423b2(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_AsyncCompileJob_ptr(
            this,
            __split_buffer_size_layout_e33e::begin(this as *mut __split_buffer_size_layout_e33e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AsyncCompileJob_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_AsyncCompileJob,
    ) {
        Self::__destruct_at_end_unique_ptr_AsyncCompileJob_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AsyncCompileJob_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_AsyncCompileJob,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e33e::end(this as *mut __split_buffer_size_layout_e33e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_AsyncCompileJob>>::destroy_unique_ptr_AsyncCompileJob_0(
                *__split_buffer_size_layout_e33e::__get_allocator(this as *mut __split_buffer_size_layout_e33e),
                end,
            );
        }
        __split_buffer_size_layout_e33e::__set_sentinel(this as *mut __split_buffer_size_layout_e33e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3748d(this: *mut Self) {
        Self::__Cr_clear_423b2(this);
        if !__split_buffer_size_layout_e33e::__front_cap(this as *mut __split_buffer_size_layout_e33e).is_null() {
            allocator_traits::<allocator<unique_ptr_AsyncCompileJob>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e33e::__get_allocator(this as *mut __split_buffer_size_layout_e33e),
                __split_buffer_size_layout_e33e::__front_cap(this as *mut __split_buffer_size_layout_e33e),
                __split_buffer_size_layout_e33e::capacity(this as *const __split_buffer_size_layout_e33e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CompilationEventCallback> {
    #[inline]
    pub unsafe fn __Cr_clear_09745(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
            this,
            __split_buffer_size_layout_2557::begin(this as *mut __split_buffer_size_layout_2557),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CompilationEventCallback,
    ) {
        Self::__destruct_at_end_unique_ptr_CompilationEventCallback_ptr_false_t(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CompilationEventCallback_ptr_false_t(
        this: *mut Self,
        __new_last: *mut unique_ptr_CompilationEventCallback,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2557::end(this as *mut __split_buffer_size_layout_2557);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CompilationEventCallback>>::destroy_b1dc(
                *__split_buffer_size_layout_2557::__get_allocator(this as *mut __split_buffer_size_layout_2557),
                end,
            );
        }
        __split_buffer_size_layout_2557::__set_sentinel(this as *mut __split_buffer_size_layout_2557, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_59290(this: *mut Self) {
        Self::__Cr_clear_09745(this);
        if !__split_buffer_size_layout_2557::__front_cap(this as *mut __split_buffer_size_layout_2557).is_null() {
            allocator_traits::<allocator<unique_ptr_CompilationEventCallback>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2557::__get_allocator(this as *mut __split_buffer_size_layout_2557),
                __split_buffer_size_layout_2557::__front_cap(this as *mut __split_buffer_size_layout_2557),
                __split_buffer_size_layout_2557::capacity(this as *const __split_buffer_size_layout_2557),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_StackMemory> {
    #[inline]
    pub unsafe fn __Cr_clear_debfc(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_StackMemory_ptr(
            this,
            __split_buffer_size_layout_6951::begin(this as *mut __split_buffer_size_layout_6951),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_StackMemory_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_StackMemory,
    ) {
        Self::__destruct_at_end_unique_ptr_StackMemory_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_StackMemory_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_StackMemory,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6951::end(this as *mut __split_buffer_size_layout_6951);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_StackMemory>>::destroy_unique_ptr_StackMemory_0(
                *__split_buffer_size_layout_6951::__get_allocator(this as *mut __split_buffer_size_layout_6951),
                end,
            );
        }
        __split_buffer_size_layout_6951::__set_sentinel(this as *mut __split_buffer_size_layout_6951, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_264ce(this: *mut Self) {
        Self::__Cr_clear_debfc(this);
        if !__split_buffer_size_layout_6951::__front_cap(this as *mut __split_buffer_size_layout_6951).is_null() {
            allocator_traits::<allocator<unique_ptr_StackMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6951::__get_allocator(this as *mut __split_buffer_size_layout_6951),
                __split_buffer_size_layout_6951::__front_cap(this as *mut __split_buffer_size_layout_6951),
                __split_buffer_size_layout_6951::capacity(this as *const __split_buffer_size_layout_6951),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_WasmCode> {
    #[inline]
    pub unsafe fn __Cr_clear_7f527(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_WasmCode_ptr(
            this,
            __split_buffer_size_layout_618e::begin(this as *mut __split_buffer_size_layout_618e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_WasmCode_ptr(this: *mut Self, __new_last: *mut unique_ptr_WasmCode) {
        Self::__destruct_at_end_unique_ptr_WasmCode_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_WasmCode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_WasmCode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_618e::end(this as *mut __split_buffer_size_layout_618e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_WasmCode>>::destroy_unique_ptr_WasmCode_0(
                *__split_buffer_size_layout_618e::__get_allocator(this as *mut __split_buffer_size_layout_618e),
                end,
            );
        }
        __split_buffer_size_layout_618e::__set_sentinel(this as *mut __split_buffer_size_layout_618e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3ba13(this: *mut Self) {
        Self::__Cr_clear_7f527(this);
        if !__split_buffer_size_layout_618e::__front_cap(this as *mut __split_buffer_size_layout_618e).is_null() {
            allocator_traits::<allocator<unique_ptr_WasmCode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_618e::__get_allocator(this as *mut __split_buffer_size_layout_618e),
                __split_buffer_size_layout_618e::__front_cap(this as *mut __split_buffer_size_layout_618e),
                __split_buffer_size_layout_618e::capacity(this as *const __split_buffer_size_layout_618e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_WorkerThread> {
    #[inline]
    pub unsafe fn __Cr_clear_e5a9c(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_WorkerThread_ptr(
            this,
            __split_buffer_size_layout_8be5::begin(this as *mut __split_buffer_size_layout_8be5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_WorkerThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_WorkerThread,
    ) {
        Self::__destruct_at_end_unique_ptr_WorkerThread_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_WorkerThread_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_WorkerThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8be5::end(this as *mut __split_buffer_size_layout_8be5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_WorkerThread>>::destroy_unique_ptr_WorkerThread_0(
                *__split_buffer_size_layout_8be5::__get_allocator(this as *mut __split_buffer_size_layout_8be5),
                end,
            );
        }
        __split_buffer_size_layout_8be5::__set_sentinel(this as *mut __split_buffer_size_layout_8be5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2b689(this: *mut Self) {
        Self::__Cr_clear_e5a9c(this);
        if !__split_buffer_size_layout_8be5::__front_cap(this as *mut __split_buffer_size_layout_8be5).is_null() {
            allocator_traits::<allocator<unique_ptr_WorkerThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8be5::__get_allocator(this as *mut __split_buffer_size_layout_8be5),
                __split_buffer_size_layout_8be5::__front_cap(this as *mut __split_buffer_size_layout_8be5),
                __split_buffer_size_layout_8be5::capacity(this as *const __split_buffer_size_layout_8be5),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk> {
    #[inline]
    pub unsafe fn __Cr_clear_b96dc(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
            this,
            __split_buffer_size_layout_708d::begin(this as *mut __split_buffer_size_layout_708d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TraceBufferChunk,
    ) {
        Self::__destruct_at_end_unique_ptr_TraceBufferChunk_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TraceBufferChunk_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_TraceBufferChunk,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_708d::end(this as *mut __split_buffer_size_layout_708d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_TraceBufferChunk>>::destroy_unique_ptr_TraceBufferChunk_0(
                *__split_buffer_size_layout_708d::__get_allocator(this as *mut __split_buffer_size_layout_708d),
                end,
            );
        }
        __split_buffer_size_layout_708d::__set_sentinel(this as *mut __split_buffer_size_layout_708d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_848d5(this: *mut Self) {
        Self::__Cr_clear_b96dc(this);
        if !__split_buffer_size_layout_708d::__front_cap(this as *mut __split_buffer_size_layout_708d).is_null() {
            allocator_traits::<allocator<unique_ptr_TraceBufferChunk>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_708d::__get_allocator(this as *mut __split_buffer_size_layout_708d),
                __split_buffer_size_layout_708d::__front_cap(this as *mut __split_buffer_size_layout_708d),
                __split_buffer_size_layout_708d::capacity(this as *const __split_buffer_size_layout_708d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_V8DebuggerScript> {
    #[inline]
    pub unsafe fn __Cr_clear_6925f(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_V8DebuggerScript_ptr(
            this,
            __split_buffer_size_layout_8435::begin(this as *mut __split_buffer_size_layout_8435),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_V8DebuggerScript_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_V8DebuggerScript,
    ) {
        Self::__destruct_at_end_unique_ptr_V8DebuggerScript_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_V8DebuggerScript_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_V8DebuggerScript,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8435::end(this as *mut __split_buffer_size_layout_8435);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_V8DebuggerScript>>::destroy_unique_ptr_V8DebuggerScript_0(
                *__split_buffer_size_layout_8435::__get_allocator(this as *mut __split_buffer_size_layout_8435),
                end,
            );
        }
        __split_buffer_size_layout_8435::__set_sentinel(this as *mut __split_buffer_size_layout_8435, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b932d(this: *mut Self) {
        Self::__Cr_clear_6925f(this);
        if !__split_buffer_size_layout_8435::__front_cap(this as *mut __split_buffer_size_layout_8435).is_null() {
            allocator_traits::<allocator<unique_ptr_V8DebuggerScript>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8435::__get_allocator(this as *mut __split_buffer_size_layout_8435),
                __split_buffer_size_layout_8435::__front_cap(this as *mut __split_buffer_size_layout_8435),
                __split_buffer_size_layout_8435::capacity(this as *const __split_buffer_size_layout_8435),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba> {
    #[inline]
    pub unsafe fn __Cr_clear_63fea(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Inspectable_ptr(
            this,
            __split_buffer_size_layout_3238::begin(this as *mut __split_buffer_size_layout_3238),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Inspectable_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        Self::__destruct_at_end_unique_ptr_Inspectable_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_d525(
        this: *mut Self,
        __first: move_iterator<*mut __Cr_unique_ptr_Inspectable_231ba>,
        __last: move_iterator<*mut __Cr_unique_ptr_Inspectable_231ba>,
    ) {
        Self::__construct_at_end_with_size_d371(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<__Cr_unique_ptr_Inspectable_231ba>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_d371(
        this: *mut Self,
        mut __first: move_iterator<*mut __Cr_unique_ptr_Inspectable_231ba>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_b6f7__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_3238::end(this as *mut __split_buffer_size_layout_3238),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_construct_T_T_T_361_827cb::<
                V8InspectorSession_Inspectable,
            >(
                *__split_buffer_size_layout_3238::__get_allocator(this as *mut __split_buffer_size_layout_3238),
                tx.__pos_,
                move_iterator::<*mut __Cr_unique_ptr_Inspectable_231ba>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut __Cr_unique_ptr_Inspectable_231ba>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Inspectable_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Inspectable_231ba,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3238::end(this as *mut __split_buffer_size_layout_3238);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::destroy_unique_ptr_Inspectable_0(
                *__split_buffer_size_layout_3238::__get_allocator(this as *mut __split_buffer_size_layout_3238),
                end,
            );
        }
        __split_buffer_size_layout_3238::__set_sentinel(this as *mut __split_buffer_size_layout_3238, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6672a(this: *mut Self) {
        Self::__Cr_clear_63fea(this);
        if !__split_buffer_size_layout_3238::__front_cap(this as *mut __split_buffer_size_layout_3238).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3238::__get_allocator(this as *mut __split_buffer_size_layout_3238),
                __split_buffer_size_layout_3238::__front_cap(this as *mut __split_buffer_size_layout_3238),
                __split_buffer_size_layout_3238::capacity(this as *const __split_buffer_size_layout_3238),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_unique_ptr_Inspectable(this: *mut Self, __args: *mut __Cr_unique_ptr_Inspectable_231ba) {
        let mut end = __split_buffer_size_layout_3238::end(this as *mut __split_buffer_size_layout_3238);
        if __split_buffer_size_layout_3238::__back_spare(this as *const __split_buffer_size_layout_3238) == 0 {
            if __split_buffer_size_layout_3238::__front_spare(this as *const __split_buffer_size_layout_3238) > 0 {
                let mut d =
                    __split_buffer_size_layout_3238::__front_spare(this as *const __split_buffer_size_layout_3238)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__18ce(
                    __split_buffer_size_layout_3238::begin(this as *mut __split_buffer_size_layout_3238),
                    end,
                    __split_buffer_size_layout_3238::begin(this as *mut __split_buffer_size_layout_3238)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_3238::__set_valid_range(
                    this as *mut __split_buffer_size_layout_3238,
                    __split_buffer_size_layout_3238::begin(this as *mut __split_buffer_size_layout_3238)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_3238::capacity(
                        this as *const __split_buffer_size_layout_3238,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_3238::__get_allocator(this as *mut __split_buffer_size_layout_3238),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_d525(
                    t,
                    move_iterator::<*mut __Cr_unique_ptr_Inspectable_231ba>::new(
                        __split_buffer_size_layout_3238::begin(this as *mut __split_buffer_size_layout_3238),
                    ),
                    move_iterator::<*mut __Cr_unique_ptr_Inspectable_231ba>::new(end),
                );
                __split_buffer_size_layout_3238::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_3238,
                    t as *mut __split_buffer_size_layout_3238,
                );
            }
        }
        allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_construct_T_T_T_361_827cb::<
            V8InspectorSession_Inspectable,
        >(
            *__split_buffer_size_layout_3238::__get_allocator(this as *mut __split_buffer_size_layout_3238), end, __args
        );
        end = end.add(1);
        __split_buffer_size_layout_3238::__set_sentinel(this as *mut __split_buffer_size_layout_3238, end);
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_25ae3> {
    #[inline]
    pub unsafe fn __Cr_clear_f1d05(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_9f2a0(
            this,
            __split_buffer_size_layout_956d::begin(this as *mut __split_buffer_size_layout_956d),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_9f2a0(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_false_type_086b0(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_false_type_086b0(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_25ae3,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_956d::end(this as *mut __split_buffer_size_layout_956d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_25ae3>>::__Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_b4d62(*__split_buffer_size_layout_956d::__get_allocator(this as *mut __split_buffer_size_layout_956d), end);
        }
        __split_buffer_size_layout_956d::__set_sentinel(this as *mut __split_buffer_size_layout_956d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a342a(this: *mut Self) {
        Self::__Cr_clear_f1d05(this);
        if !__split_buffer_size_layout_956d::__front_cap(this as *mut __split_buffer_size_layout_956d).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_25ae3>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_956d::__get_allocator(this as *mut __split_buffer_size_layout_956d),
                __split_buffer_size_layout_956d::__front_cap(this as *mut __split_buffer_size_layout_956d),
                __split_buffer_size_layout_956d::capacity(this as *const __split_buffer_size_layout_956d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_BreakLocation> {
    #[inline]
    pub unsafe fn __Cr_clear_97ef6(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_BreakLocation_ptr(
            this,
            __split_buffer_size_layout_3e67::begin(this as *mut __split_buffer_size_layout_3e67),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BreakLocation_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BreakLocation,
    ) {
        Self::__destruct_at_end_unique_ptr_BreakLocation_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BreakLocation_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_BreakLocation,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3e67::end(this as *mut __split_buffer_size_layout_3e67);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_BreakLocation>>::destroy_unique_ptr_BreakLocation_0(
                *__split_buffer_size_layout_3e67::__get_allocator(this as *mut __split_buffer_size_layout_3e67),
                end,
            );
        }
        __split_buffer_size_layout_3e67::__set_sentinel(this as *mut __split_buffer_size_layout_3e67, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9da3e(this: *mut Self) {
        Self::__Cr_clear_97ef6(this);
        if !__split_buffer_size_layout_3e67::__front_cap(this as *mut __split_buffer_size_layout_3e67).is_null() {
            allocator_traits::<allocator<unique_ptr_BreakLocation>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3e67::__get_allocator(this as *mut __split_buffer_size_layout_3e67),
                __split_buffer_size_layout_3e67::__front_cap(this as *mut __split_buffer_size_layout_3e67),
                __split_buffer_size_layout_3e67::capacity(this as *const __split_buffer_size_layout_3e67),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_bd9ae> {
    #[inline]
    pub unsafe fn __Cr_clear_b5004(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_CallFrame_ptr_1d6bd(
            this,
            __split_buffer_size_layout_ce4a::begin(this as *mut __split_buffer_size_layout_ce4a),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_CallFrame_ptr_1d6bd(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_CallFrame_ptr_false_type_f58b8(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_CallFrame_ptr_false_type_f58b8(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_bd9ae,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ce4a::end(this as *mut __split_buffer_size_layout_ce4a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_bd9ae>>::__Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_d7c68(*__split_buffer_size_layout_ce4a::__get_allocator(this as *mut __split_buffer_size_layout_ce4a), end);
        }
        __split_buffer_size_layout_ce4a::__set_sentinel(this as *mut __split_buffer_size_layout_ce4a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7983e(this: *mut Self) {
        Self::__Cr_clear_b5004(this);
        if !__split_buffer_size_layout_ce4a::__front_cap(this as *mut __split_buffer_size_layout_ce4a).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_bd9ae>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ce4a::__get_allocator(this as *mut __split_buffer_size_layout_ce4a),
                __split_buffer_size_layout_ce4a::__front_cap(this as *mut __split_buffer_size_layout_ce4a),
                __split_buffer_size_layout_ce4a::capacity(this as *const __split_buffer_size_layout_ce4a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_DebugSymbols> {
    #[inline]
    pub unsafe fn __Cr_clear_c5cd6(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_DebugSymbols_ptr(
            this,
            __split_buffer_size_layout_b34e::begin(this as *mut __split_buffer_size_layout_b34e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_DebugSymbols_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_DebugSymbols,
    ) {
        Self::__destruct_at_end_unique_ptr_DebugSymbols_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_DebugSymbols_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_DebugSymbols,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b34e::end(this as *mut __split_buffer_size_layout_b34e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_DebugSymbols>>::destroy_unique_ptr_DebugSymbols_0(
                *__split_buffer_size_layout_b34e::__get_allocator(this as *mut __split_buffer_size_layout_b34e),
                end,
            );
        }
        __split_buffer_size_layout_b34e::__set_sentinel(this as *mut __split_buffer_size_layout_b34e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a8924(this: *mut Self) {
        Self::__Cr_clear_c5cd6(this);
        if !__split_buffer_size_layout_b34e::__front_cap(this as *mut __split_buffer_size_layout_b34e).is_null() {
            allocator_traits::<allocator<unique_ptr_DebugSymbols>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b34e::__get_allocator(this as *mut __split_buffer_size_layout_b34e),
                __split_buffer_size_layout_b34e::__front_cap(this as *mut __split_buffer_size_layout_b34e),
                __split_buffer_size_layout_b34e::capacity(this as *const __split_buffer_size_layout_b34e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Location> {
    #[inline]
    pub unsafe fn __Cr_clear_62af5(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Location_ptr(
            this,
            __split_buffer_size_layout_1f4c::begin(this as *mut __split_buffer_size_layout_1f4c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Location_ptr(this: *mut Self, __new_last: *mut unique_ptr_Location) {
        Self::__destruct_at_end_unique_ptr_Location_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Location_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Location,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1f4c::end(this as *mut __split_buffer_size_layout_1f4c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Location>>::destroy_unique_ptr_Location_0(
                *__split_buffer_size_layout_1f4c::__get_allocator(this as *mut __split_buffer_size_layout_1f4c),
                end,
            );
        }
        __split_buffer_size_layout_1f4c::__set_sentinel(this as *mut __split_buffer_size_layout_1f4c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4564e(this: *mut Self) {
        Self::__Cr_clear_62af5(this);
        if !__split_buffer_size_layout_1f4c::__front_cap(this as *mut __split_buffer_size_layout_1f4c).is_null() {
            allocator_traits::<allocator<unique_ptr_Location>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1f4c::__get_allocator(this as *mut __split_buffer_size_layout_1f4c),
                __split_buffer_size_layout_1f4c::__front_cap(this as *mut __split_buffer_size_layout_1f4c),
                __split_buffer_size_layout_1f4c::capacity(this as *const __split_buffer_size_layout_1f4c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_LocationRange> {
    #[inline]
    pub unsafe fn __Cr_clear_75e85(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_LocationRange_ptr(
            this,
            __split_buffer_size_layout_b5d0::begin(this as *mut __split_buffer_size_layout_b5d0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_LocationRange_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_LocationRange,
    ) {
        Self::__destruct_at_end_unique_ptr_LocationRange_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_LocationRange_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_LocationRange,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b5d0::end(this as *mut __split_buffer_size_layout_b5d0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_LocationRange>>::destroy_unique_ptr_LocationRange_0(
                *__split_buffer_size_layout_b5d0::__get_allocator(this as *mut __split_buffer_size_layout_b5d0),
                end,
            );
        }
        __split_buffer_size_layout_b5d0::__set_sentinel(this as *mut __split_buffer_size_layout_b5d0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a9929(this: *mut Self) {
        Self::__Cr_clear_75e85(this);
        if !__split_buffer_size_layout_b5d0::__front_cap(this as *mut __split_buffer_size_layout_b5d0).is_null() {
            allocator_traits::<allocator<unique_ptr_LocationRange>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b5d0::__get_allocator(this as *mut __split_buffer_size_layout_b5d0),
                __split_buffer_size_layout_b5d0::__front_cap(this as *mut __split_buffer_size_layout_b5d0),
                __split_buffer_size_layout_b5d0::capacity(this as *const __split_buffer_size_layout_b5d0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn __Cr_clear_a62c0(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr(
            this,
            __split_buffer_size_layout_fdc1::begin(this as *mut __split_buffer_size_layout_fdc1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ResolvedBreakpoint,
    ) {
        Self::__destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ResolvedBreakpoint,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_fdc1::end(this as *mut __split_buffer_size_layout_fdc1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ResolvedBreakpoint>>::destroy_unique_ptr_ResolvedBreakpoint_0(
                *__split_buffer_size_layout_fdc1::__get_allocator(this as *mut __split_buffer_size_layout_fdc1),
                end,
            );
        }
        __split_buffer_size_layout_fdc1::__set_sentinel(this as *mut __split_buffer_size_layout_fdc1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d2327(this: *mut Self) {
        Self::__Cr_clear_a62c0(this);
        if !__split_buffer_size_layout_fdc1::__front_cap(this as *mut __split_buffer_size_layout_fdc1).is_null() {
            allocator_traits::<allocator<unique_ptr_ResolvedBreakpoint>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_fdc1::__get_allocator(this as *mut __split_buffer_size_layout_fdc1),
                __split_buffer_size_layout_fdc1::__front_cap(this as *mut __split_buffer_size_layout_fdc1),
                __split_buffer_size_layout_fdc1::capacity(this as *const __split_buffer_size_layout_fdc1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Scope> {
    #[inline]
    pub unsafe fn __Cr_clear_78384(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Scope_ptr(
            this,
            __split_buffer_size_layout_cd1d::begin(this as *mut __split_buffer_size_layout_cd1d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Scope_ptr(this: *mut Self, __new_last: *mut unique_ptr_Scope) {
        Self::__destruct_at_end_unique_ptr_Scope_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Scope_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Scope,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cd1d::end(this as *mut __split_buffer_size_layout_cd1d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Scope>>::destroy_unique_ptr_Scope_0(
                *__split_buffer_size_layout_cd1d::__get_allocator(this as *mut __split_buffer_size_layout_cd1d),
                end,
            );
        }
        __split_buffer_size_layout_cd1d::__set_sentinel(this as *mut __split_buffer_size_layout_cd1d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25028(this: *mut Self) {
        Self::__Cr_clear_78384(this);
        if !__split_buffer_size_layout_cd1d::__front_cap(this as *mut __split_buffer_size_layout_cd1d).is_null() {
            allocator_traits::<allocator<unique_ptr_Scope>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cd1d::__get_allocator(this as *mut __split_buffer_size_layout_cd1d),
                __split_buffer_size_layout_cd1d::__front_cap(this as *mut __split_buffer_size_layout_cd1d),
                __split_buffer_size_layout_cd1d::capacity(this as *const __split_buffer_size_layout_cd1d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ScriptPosition> {
    #[inline]
    pub unsafe fn __Cr_clear_287b1(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ScriptPosition_ptr(
            this,
            __split_buffer_size_layout_a57d::begin(this as *mut __split_buffer_size_layout_a57d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ScriptPosition_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptPosition,
    ) {
        Self::__destruct_at_end_unique_ptr_ScriptPosition_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ScriptPosition_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptPosition,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a57d::end(this as *mut __split_buffer_size_layout_a57d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ScriptPosition>>::destroy_unique_ptr_ScriptPosition_0(
                *__split_buffer_size_layout_a57d::__get_allocator(this as *mut __split_buffer_size_layout_a57d),
                end,
            );
        }
        __split_buffer_size_layout_a57d::__set_sentinel(this as *mut __split_buffer_size_layout_a57d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c3c58(this: *mut Self) {
        Self::__Cr_clear_287b1(this);
        if !__split_buffer_size_layout_a57d::__front_cap(this as *mut __split_buffer_size_layout_a57d).is_null() {
            allocator_traits::<allocator<unique_ptr_ScriptPosition>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a57d::__get_allocator(this as *mut __split_buffer_size_layout_a57d),
                __split_buffer_size_layout_a57d::__front_cap(this as *mut __split_buffer_size_layout_a57d),
                __split_buffer_size_layout_a57d::capacity(this as *const __split_buffer_size_layout_a57d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_f5056> {
    #[inline]
    pub unsafe fn __Cr_clear_ced24(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_0fb20(
            this,
            __split_buffer_size_layout_452b::begin(this as *mut __split_buffer_size_layout_452b),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_0fb20(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_f5056,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_false_type_4f758(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SearchMatch_ptr_false_type_4f758(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_f5056,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_452b::end(this as *mut __split_buffer_size_layout_452b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_f5056>>::__Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_d8591(*__split_buffer_size_layout_452b::__get_allocator(this as *mut __split_buffer_size_layout_452b), end);
        }
        __split_buffer_size_layout_452b::__set_sentinel(this as *mut __split_buffer_size_layout_452b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_08315(this: *mut Self) {
        Self::__Cr_clear_ced24(this);
        if !__split_buffer_size_layout_452b::__front_cap(this as *mut __split_buffer_size_layout_452b).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_f5056>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_452b::__get_allocator(this as *mut __split_buffer_size_layout_452b),
                __split_buffer_size_layout_452b::__front_cap(this as *mut __split_buffer_size_layout_452b),
                __split_buffer_size_layout_452b::capacity(this as *const __split_buffer_size_layout_452b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CollectGarbageCallback> {
    #[inline]
    pub unsafe fn __Cr_clear_4befe(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CollectGarbageCallback_ptr(
            this,
            __split_buffer_size_layout_0247::begin(this as *mut __split_buffer_size_layout_0247),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CollectGarbageCallback_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CollectGarbageCallback,
    ) {
        Self::__destruct_at_end_unique_ptr_CollectGarbageCallback_ptr_false_typ(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CollectGarbageCallback_ptr_false_typ(
        this: *mut Self,
        __new_last: *mut unique_ptr_CollectGarbageCallback,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0247::end(this as *mut __split_buffer_size_layout_0247);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CollectGarbageCallback>>::destroy_3966(
                *__split_buffer_size_layout_0247::__get_allocator(this as *mut __split_buffer_size_layout_0247),
                end,
            );
        }
        __split_buffer_size_layout_0247::__set_sentinel(this as *mut __split_buffer_size_layout_0247, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e3493(this: *mut Self) {
        Self::__Cr_clear_4befe(this);
        if !__split_buffer_size_layout_0247::__front_cap(this as *mut __split_buffer_size_layout_0247).is_null() {
            allocator_traits::<allocator<unique_ptr_CollectGarbageCallback>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0247::__get_allocator(this as *mut __split_buffer_size_layout_0247),
                __split_buffer_size_layout_0247::__front_cap(this as *mut __split_buffer_size_layout_0247),
                __split_buffer_size_layout_0247::capacity(this as *const __split_buffer_size_layout_0247),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn __Cr_clear_e9269(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr(
            this,
            __split_buffer_size_layout_5e40::begin(this as *mut __split_buffer_size_layout_5e40),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileNode,
    ) {
        Self::__destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr_false_ty(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr_false_ty(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileNode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5e40::end(this as *mut __split_buffer_size_layout_5e40);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileNode>>::destroy_6bf2(
                *__split_buffer_size_layout_5e40::__get_allocator(this as *mut __split_buffer_size_layout_5e40),
                end,
            );
        }
        __split_buffer_size_layout_5e40::__set_sentinel(this as *mut __split_buffer_size_layout_5e40, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b0ada(this: *mut Self) {
        Self::__Cr_clear_e9269(this);
        if !__split_buffer_size_layout_5e40::__front_cap(this as *mut __split_buffer_size_layout_5e40).is_null() {
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileNode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5e40::__get_allocator(this as *mut __split_buffer_size_layout_5e40),
                __split_buffer_size_layout_5e40::__front_cap(this as *mut __split_buffer_size_layout_5e40),
                __split_buffer_size_layout_5e40::capacity(this as *const __split_buffer_size_layout_5e40),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn __Cr_clear_06c6a(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr(
            this,
            __split_buffer_size_layout_8050::begin(this as *mut __split_buffer_size_layout_8050),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileSample,
    ) {
        Self::__destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr_false_(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr_false_(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileSample,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8050::end(this as *mut __split_buffer_size_layout_8050);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileSample>>::destroy_28e3(
                *__split_buffer_size_layout_8050::__get_allocator(this as *mut __split_buffer_size_layout_8050),
                end,
            );
        }
        __split_buffer_size_layout_8050::__set_sentinel(this as *mut __split_buffer_size_layout_8050, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fe6b0(this: *mut Self) {
        Self::__Cr_clear_06c6a(this);
        if !__split_buffer_size_layout_8050::__front_cap(this as *mut __split_buffer_size_layout_8050).is_null() {
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileSample>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8050::__get_allocator(this as *mut __split_buffer_size_layout_8050),
                __split_buffer_size_layout_8050::__front_cap(this as *mut __split_buffer_size_layout_8050),
                __split_buffer_size_layout_8050::capacity(this as *const __split_buffer_size_layout_8050),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CoverageRange> {
    #[inline]
    pub unsafe fn __Cr_clear_6337b(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CoverageRange_ptr(
            this,
            __split_buffer_size_layout_1509::begin(this as *mut __split_buffer_size_layout_1509),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CoverageRange_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CoverageRange,
    ) {
        Self::__destruct_at_end_unique_ptr_CoverageRange_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CoverageRange_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CoverageRange,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1509::end(this as *mut __split_buffer_size_layout_1509);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CoverageRange>>::destroy_unique_ptr_CoverageRange_0(
                *__split_buffer_size_layout_1509::__get_allocator(this as *mut __split_buffer_size_layout_1509),
                end,
            );
        }
        __split_buffer_size_layout_1509::__set_sentinel(this as *mut __split_buffer_size_layout_1509, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f19b0(this: *mut Self) {
        Self::__Cr_clear_6337b(this);
        if !__split_buffer_size_layout_1509::__front_cap(this as *mut __split_buffer_size_layout_1509).is_null() {
            allocator_traits::<allocator<unique_ptr_CoverageRange>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1509::__get_allocator(this as *mut __split_buffer_size_layout_1509),
                __split_buffer_size_layout_1509::__front_cap(this as *mut __split_buffer_size_layout_1509),
                __split_buffer_size_layout_1509::capacity(this as *const __split_buffer_size_layout_1509),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_FunctionCoverage> {
    #[inline]
    pub unsafe fn __Cr_clear_d7e31(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_FunctionCoverage_ptr(
            this,
            __split_buffer_size_layout_40af::begin(this as *mut __split_buffer_size_layout_40af),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_FunctionCoverage_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_FunctionCoverage,
    ) {
        Self::__destruct_at_end_unique_ptr_FunctionCoverage_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_FunctionCoverage_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_FunctionCoverage,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_40af::end(this as *mut __split_buffer_size_layout_40af);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_FunctionCoverage>>::destroy_unique_ptr_FunctionCoverage_0(
                *__split_buffer_size_layout_40af::__get_allocator(this as *mut __split_buffer_size_layout_40af),
                end,
            );
        }
        __split_buffer_size_layout_40af::__set_sentinel(this as *mut __split_buffer_size_layout_40af, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3c1ba(this: *mut Self) {
        Self::__Cr_clear_d7e31(this);
        if !__split_buffer_size_layout_40af::__front_cap(this as *mut __split_buffer_size_layout_40af).is_null() {
            allocator_traits::<allocator<unique_ptr_FunctionCoverage>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_40af::__get_allocator(this as *mut __split_buffer_size_layout_40af),
                __split_buffer_size_layout_40af::__front_cap(this as *mut __split_buffer_size_layout_40af),
                __split_buffer_size_layout_40af::capacity(this as *const __split_buffer_size_layout_40af),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_PositionTickInfo> {
    #[inline]
    pub unsafe fn __Cr_clear_d9bae(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_PositionTickInfo_ptr(
            this,
            __Cr___split_buffer_size_layout_1e79_01e79::begin(this as *mut __Cr___split_buffer_size_layout_1e79_01e79),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PositionTickInfo_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PositionTickInfo,
    ) {
        Self::__destruct_at_end_unique_ptr_PositionTickInfo_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PositionTickInfo_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_PositionTickInfo,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_1e79_01e79::end(this as *mut __Cr___split_buffer_size_layout_1e79_01e79);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_PositionTickInfo>>::destroy_unique_ptr_PositionTickInfo_0(
                *__Cr___split_buffer_size_layout_1e79_01e79::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1e79_01e79,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1e79_01e79::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1e79_01e79,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6c6d(this: *mut Self) {
        Self::__Cr_clear_d9bae(this);
        if !__Cr___split_buffer_size_layout_1e79_01e79::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1e79_01e79,
        )
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr_PositionTickInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1e79_01e79::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1e79_01e79,
                ),
                __Cr___split_buffer_size_layout_1e79_01e79::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1e79_01e79,
                ),
                __Cr___split_buffer_size_layout_1e79_01e79::capacity(
                    this as *const __Cr___split_buffer_size_layout_1e79_01e79,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ProfileNode> {
    #[inline]
    pub unsafe fn __Cr_clear_9b5e5(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ProfileNode_ptr(
            this,
            __split_buffer_size_layout_1d4a::begin(this as *mut __split_buffer_size_layout_1d4a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ProfileNode_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ProfileNode,
    ) {
        Self::__destruct_at_end_unique_ptr_ProfileNode_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ProfileNode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ProfileNode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1d4a::end(this as *mut __split_buffer_size_layout_1d4a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ProfileNode>>::destroy_unique_ptr_ProfileNode_0(
                *__split_buffer_size_layout_1d4a::__get_allocator(this as *mut __split_buffer_size_layout_1d4a),
                end,
            );
        }
        __split_buffer_size_layout_1d4a::__set_sentinel(this as *mut __split_buffer_size_layout_1d4a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_188c0(this: *mut Self) {
        Self::__Cr_clear_9b5e5(this);
        if !__split_buffer_size_layout_1d4a::__front_cap(this as *mut __split_buffer_size_layout_1d4a).is_null() {
            allocator_traits::<allocator<unique_ptr_ProfileNode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1d4a::__get_allocator(this as *mut __split_buffer_size_layout_1d4a),
                __split_buffer_size_layout_1d4a::__front_cap(this as *mut __split_buffer_size_layout_1d4a),
                __split_buffer_size_layout_1d4a::capacity(this as *const __split_buffer_size_layout_1d4a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ScriptCoverage> {
    #[inline]
    pub unsafe fn __Cr_clear_36f9a(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ScriptCoverage_ptr(
            this,
            __split_buffer_size_layout_7eaf::begin(this as *mut __split_buffer_size_layout_7eaf),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ScriptCoverage_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptCoverage,
    ) {
        Self::__destruct_at_end_unique_ptr_ScriptCoverage_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ScriptCoverage_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptCoverage,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7eaf::end(this as *mut __split_buffer_size_layout_7eaf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ScriptCoverage>>::destroy_unique_ptr_ScriptCoverage_0(
                *__split_buffer_size_layout_7eaf::__get_allocator(this as *mut __split_buffer_size_layout_7eaf),
                end,
            );
        }
        __split_buffer_size_layout_7eaf::__set_sentinel(this as *mut __split_buffer_size_layout_7eaf, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dbb17(this: *mut Self) {
        Self::__Cr_clear_36f9a(this);
        if !__split_buffer_size_layout_7eaf::__front_cap(this as *mut __split_buffer_size_layout_7eaf).is_null() {
            allocator_traits::<allocator<unique_ptr_ScriptCoverage>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7eaf::__get_allocator(this as *mut __split_buffer_size_layout_7eaf),
                __split_buffer_size_layout_7eaf::__front_cap(this as *mut __split_buffer_size_layout_7eaf),
                __split_buffer_size_layout_7eaf::capacity(this as *const __split_buffer_size_layout_7eaf),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CallArgument> {
    #[inline]
    pub unsafe fn __Cr_clear_3e9cc(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CallArgument_ptr(
            this,
            __split_buffer_size_layout_718b::begin(this as *mut __split_buffer_size_layout_718b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CallArgument_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CallArgument,
    ) {
        Self::__destruct_at_end_unique_ptr_CallArgument_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CallArgument_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CallArgument,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_718b::end(this as *mut __split_buffer_size_layout_718b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CallArgument>>::destroy_unique_ptr_CallArgument_0(
                *__split_buffer_size_layout_718b::__get_allocator(this as *mut __split_buffer_size_layout_718b),
                end,
            );
        }
        __split_buffer_size_layout_718b::__set_sentinel(this as *mut __split_buffer_size_layout_718b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_980fa(this: *mut Self) {
        Self::__Cr_clear_3e9cc(this);
        if !__split_buffer_size_layout_718b::__front_cap(this as *mut __split_buffer_size_layout_718b).is_null() {
            allocator_traits::<allocator<unique_ptr_CallArgument>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_718b::__get_allocator(this as *mut __split_buffer_size_layout_718b),
                __split_buffer_size_layout_718b::__front_cap(this as *mut __split_buffer_size_layout_718b),
                __split_buffer_size_layout_718b::capacity(this as *const __split_buffer_size_layout_718b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_2b440> {
    #[inline]
    pub unsafe fn __Cr_clear_33aad(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_CallFrame_ptr_14609(
            this,
            __split_buffer_size_layout_8d53::begin(this as *mut __split_buffer_size_layout_8d53),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_CallFrame_ptr_14609(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_2b440,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_CallFrame_ptr_false_type_d4409(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_CallFrame_ptr_false_type_d4409(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_2b440,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8d53::end(this as *mut __split_buffer_size_layout_8d53);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_2b440>>::__Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_02219(*__split_buffer_size_layout_8d53::__get_allocator(this as *mut __split_buffer_size_layout_8d53), end);
        }
        __split_buffer_size_layout_8d53::__set_sentinel(this as *mut __split_buffer_size_layout_8d53, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a09b7(this: *mut Self) {
        Self::__Cr_clear_33aad(this);
        if !__split_buffer_size_layout_8d53::__front_cap(this as *mut __split_buffer_size_layout_8d53).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_2b440>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8d53::__get_allocator(this as *mut __split_buffer_size_layout_8d53),
                __split_buffer_size_layout_8d53::__front_cap(this as *mut __split_buffer_size_layout_8d53),
                __split_buffer_size_layout_8d53::capacity(this as *const __split_buffer_size_layout_8d53),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_EntryPreview> {
    #[inline]
    pub unsafe fn __Cr_clear_7a1c5(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_EntryPreview_ptr(
            this,
            __split_buffer_size_layout_e0aa::begin(this as *mut __split_buffer_size_layout_e0aa),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_EntryPreview_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_EntryPreview,
    ) {
        Self::__destruct_at_end_unique_ptr_EntryPreview_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_EntryPreview_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_EntryPreview,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e0aa::end(this as *mut __split_buffer_size_layout_e0aa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_EntryPreview>>::destroy_unique_ptr_EntryPreview_0(
                *__split_buffer_size_layout_e0aa::__get_allocator(this as *mut __split_buffer_size_layout_e0aa),
                end,
            );
        }
        __split_buffer_size_layout_e0aa::__set_sentinel(this as *mut __split_buffer_size_layout_e0aa, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_be5bb(this: *mut Self) {
        Self::__Cr_clear_7a1c5(this);
        if !__split_buffer_size_layout_e0aa::__front_cap(this as *mut __split_buffer_size_layout_e0aa).is_null() {
            allocator_traits::<allocator<unique_ptr_EntryPreview>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e0aa::__get_allocator(this as *mut __split_buffer_size_layout_e0aa),
                __split_buffer_size_layout_e0aa::__front_cap(this as *mut __split_buffer_size_layout_e0aa),
                __split_buffer_size_layout_e0aa::capacity(this as *const __split_buffer_size_layout_e0aa),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn __Cr_clear_8864e(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr(
            this,
            __split_buffer_size_layout_33f1::begin(this as *mut __split_buffer_size_layout_33f1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InternalPropertyDescriptor,
    ) {
        Self::__destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr_false(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr_false(
        this: *mut Self,
        __new_last: *mut unique_ptr_InternalPropertyDescriptor,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_33f1::end(this as *mut __split_buffer_size_layout_33f1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_InternalPropertyDescriptor>>::destroy_5eb5(
                *__split_buffer_size_layout_33f1::__get_allocator(this as *mut __split_buffer_size_layout_33f1),
                end,
            );
        }
        __split_buffer_size_layout_33f1::__set_sentinel(this as *mut __split_buffer_size_layout_33f1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_493e2(this: *mut Self) {
        Self::__Cr_clear_8864e(this);
        if !__split_buffer_size_layout_33f1::__front_cap(this as *mut __split_buffer_size_layout_33f1).is_null() {
            allocator_traits::<allocator<unique_ptr_InternalPropertyDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_33f1::__get_allocator(this as *mut __split_buffer_size_layout_33f1),
                __split_buffer_size_layout_33f1::__front_cap(this as *mut __split_buffer_size_layout_33f1),
                __split_buffer_size_layout_33f1::capacity(this as *const __split_buffer_size_layout_33f1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn __Cr_clear_e847d(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr(
            this,
            __split_buffer_size_layout_ab6d::begin(this as *mut __split_buffer_size_layout_ab6d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PrivatePropertyDescriptor,
    ) {
        Self::__destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr_false_(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr_false_(
        this: *mut Self,
        __new_last: *mut unique_ptr_PrivatePropertyDescriptor,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ab6d::end(this as *mut __split_buffer_size_layout_ab6d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_PrivatePropertyDescriptor>>::destroy_b520(
                *__split_buffer_size_layout_ab6d::__get_allocator(this as *mut __split_buffer_size_layout_ab6d),
                end,
            );
        }
        __split_buffer_size_layout_ab6d::__set_sentinel(this as *mut __split_buffer_size_layout_ab6d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3f8b7(this: *mut Self) {
        Self::__Cr_clear_e847d(this);
        if !__split_buffer_size_layout_ab6d::__front_cap(this as *mut __split_buffer_size_layout_ab6d).is_null() {
            allocator_traits::<allocator<unique_ptr_PrivatePropertyDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ab6d::__get_allocator(this as *mut __split_buffer_size_layout_ab6d),
                __split_buffer_size_layout_ab6d::__front_cap(this as *mut __split_buffer_size_layout_ab6d),
                __split_buffer_size_layout_ab6d::capacity(this as *const __split_buffer_size_layout_ab6d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_PropertyDescriptor_dfb65> {
    #[inline]
    pub unsafe fn __Cr_clear_5b32c(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_PropertyDescriptor_ptr(
            this,
            __split_buffer_size_layout_0c6d::begin(this as *mut __split_buffer_size_layout_0c6d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    ) {
        Self::__destruct_at_end_unique_ptr_PropertyDescriptor_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PropertyDescriptor_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0c6d::end(this as *mut __split_buffer_size_layout_0c6d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>>::destroy_unique_ptr_PropertyDescriptor_0(*__split_buffer_size_layout_0c6d::__get_allocator(this as *mut __split_buffer_size_layout_0c6d), end);
        }
        __split_buffer_size_layout_0c6d::__set_sentinel(this as *mut __split_buffer_size_layout_0c6d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f0c33(this: *mut Self) {
        Self::__Cr_clear_5b32c(this);
        if !__split_buffer_size_layout_0c6d::__front_cap(this as *mut __split_buffer_size_layout_0c6d).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0c6d::__get_allocator(this as *mut __split_buffer_size_layout_0c6d),
                __split_buffer_size_layout_0c6d::__front_cap(this as *mut __split_buffer_size_layout_0c6d),
                __split_buffer_size_layout_0c6d::capacity(this as *const __split_buffer_size_layout_0c6d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_PropertyPreview> {
    #[inline]
    pub unsafe fn __Cr_clear_5bde4(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_PropertyPreview_ptr(
            this,
            __split_buffer_size_layout_f466::begin(this as *mut __split_buffer_size_layout_f466),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PropertyPreview_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PropertyPreview,
    ) {
        Self::__destruct_at_end_unique_ptr_PropertyPreview_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_PropertyPreview_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_PropertyPreview,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_f466::end(this as *mut __split_buffer_size_layout_f466);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_PropertyPreview>>::destroy_unique_ptr_PropertyPreview_0(
                *__split_buffer_size_layout_f466::__get_allocator(this as *mut __split_buffer_size_layout_f466),
                end,
            );
        }
        __split_buffer_size_layout_f466::__set_sentinel(this as *mut __split_buffer_size_layout_f466, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2eb09(this: *mut Self) {
        Self::__Cr_clear_5bde4(this);
        if !__split_buffer_size_layout_f466::__front_cap(this as *mut __split_buffer_size_layout_f466).is_null() {
            allocator_traits::<allocator<unique_ptr_PropertyPreview>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_f466::__get_allocator(this as *mut __split_buffer_size_layout_f466),
                __split_buffer_size_layout_f466::__front_cap(this as *mut __split_buffer_size_layout_f466),
                __split_buffer_size_layout_f466::capacity(this as *const __split_buffer_size_layout_f466),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_RemoteObject_46b3c> {
    #[inline]
    pub unsafe fn __Cr_clear_f9de2(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_RemoteObject_ptr(
            this,
            __split_buffer_size_layout_1ecf::begin(this as *mut __split_buffer_size_layout_1ecf),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_RemoteObject_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        Self::__destruct_at_end_unique_ptr_RemoteObject_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_RemoteObject_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_RemoteObject_46b3c,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1ecf::end(this as *mut __split_buffer_size_layout_1ecf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_RemoteObject_46b3c>>::destroy_unique_ptr_RemoteObject_0(
                *__split_buffer_size_layout_1ecf::__get_allocator(this as *mut __split_buffer_size_layout_1ecf),
                end,
            );
        }
        __split_buffer_size_layout_1ecf::__set_sentinel(this as *mut __split_buffer_size_layout_1ecf, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ade36(this: *mut Self) {
        Self::__Cr_clear_f9de2(this);
        if !__split_buffer_size_layout_1ecf::__front_cap(this as *mut __split_buffer_size_layout_1ecf).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_RemoteObject_46b3c>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1ecf::__get_allocator(this as *mut __split_buffer_size_layout_1ecf),
                __split_buffer_size_layout_1ecf::__front_cap(this as *mut __split_buffer_size_layout_1ecf),
                __split_buffer_size_layout_1ecf::capacity(this as *const __split_buffer_size_layout_1ecf),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_c2cac> {
    #[inline]
    pub unsafe fn __Cr_clear_bae61(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_Domain_ptr_b717b(
            this,
            __split_buffer_size_layout_3871::begin(this as *mut __split_buffer_size_layout_3871),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_Domain_ptr_b717b(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_c2cac,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_Domain_ptr_false_type_030ac(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_Domain_ptr_false_type_030ac(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_c2cac,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3871::end(this as *mut __split_buffer_size_layout_3871);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_c2cac>>::__Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_d8f63(*__split_buffer_size_layout_3871::__get_allocator(this as *mut __split_buffer_size_layout_3871), end);
        }
        __split_buffer_size_layout_3871::__set_sentinel(this as *mut __split_buffer_size_layout_3871, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_213d0(this: *mut Self) {
        Self::__Cr_clear_bae61(this);
        if !__split_buffer_size_layout_3871::__front_cap(this as *mut __split_buffer_size_layout_3871).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_c2cac>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3871::__get_allocator(this as *mut __split_buffer_size_layout_3871),
                __split_buffer_size_layout_3871::__front_cap(this as *mut __split_buffer_size_layout_3871),
                __split_buffer_size_layout_3871::capacity(this as *const __split_buffer_size_layout_3871),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_886c1> {
    #[inline]
    pub unsafe fn __Cr_clear_903ae(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_Domain_ptr_df6da(
            this,
            __split_buffer_size_layout_fb77::begin(this as *mut __split_buffer_size_layout_fb77),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_Domain_ptr_df6da(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_886c1,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_Domain_ptr_false_type_efc49(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_Domain_ptr_false_type_efc49(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_886c1,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_fb77::end(this as *mut __split_buffer_size_layout_fb77);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_886c1>>::__Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_7f321(*__split_buffer_size_layout_fb77::__get_allocator(this as *mut __split_buffer_size_layout_fb77), end);
        }
        __split_buffer_size_layout_fb77::__set_sentinel(this as *mut __split_buffer_size_layout_fb77, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d4185(this: *mut Self) {
        Self::__Cr_clear_903ae(this);
        if !__split_buffer_size_layout_fb77::__front_cap(this as *mut __split_buffer_size_layout_fb77).is_null() {
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_886c1>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_fb77::__get_allocator(this as *mut __split_buffer_size_layout_fb77),
                __split_buffer_size_layout_fb77::__front_cap(this as *mut __split_buffer_size_layout_fb77),
                __split_buffer_size_layout_fb77::capacity(this as *const __split_buffer_size_layout_fb77),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Value> {
    #[inline]
    pub unsafe fn __Cr_clear_13d4e(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Value_ptr(
            this,
            __split_buffer_size_layout_2e8a::begin(this as *mut __split_buffer_size_layout_2e8a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Value_ptr(this: *mut Self, __new_last: *mut unique_ptr_Value) {
        Self::__destruct_at_end_unique_ptr_Value_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Value_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Value,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2e8a::end(this as *mut __split_buffer_size_layout_2e8a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Value>>::destroy_unique_ptr_Value_0(
                *__split_buffer_size_layout_2e8a::__get_allocator(this as *mut __split_buffer_size_layout_2e8a),
                end,
            );
        }
        __split_buffer_size_layout_2e8a::__set_sentinel(this as *mut __split_buffer_size_layout_2e8a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5c280(this: *mut Self) {
        Self::__Cr_clear_13d4e(this);
        if !__split_buffer_size_layout_2e8a::__front_cap(this as *mut __split_buffer_size_layout_2e8a).is_null() {
            allocator_traits::<allocator<unique_ptr_Value>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2e8a::__get_allocator(this as *mut __split_buffer_size_layout_2e8a),
                __split_buffer_size_layout_2e8a::__front_cap(this as *mut __split_buffer_size_layout_2e8a),
                __split_buffer_size_layout_2e8a::capacity(this as *const __split_buffer_size_layout_2e8a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unordered_map_9342> {
    #[inline]
    pub unsafe fn __Cr_clear_15c9c(this: *mut Self) {
        Self::__destruct_at_end_unordered_map_9342_ptr(
            this,
            __split_buffer_size_layout_0989::begin(this as *mut __split_buffer_size_layout_0989),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unordered_map_9342_ptr(this: *mut Self, __new_last: *mut unordered_map_9342) {
        Self::__destruct_at_end_unordered_map_9342_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unordered_map_9342_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unordered_map_9342,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0989::end(this as *mut __split_buffer_size_layout_0989);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unordered_map_9342>>::destroy_06e1(
                *__split_buffer_size_layout_0989::__get_allocator(this as *mut __split_buffer_size_layout_0989),
                end,
            );
        }
        __split_buffer_size_layout_0989::__set_sentinel(this as *mut __split_buffer_size_layout_0989, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_50f1f(this: *mut Self) {
        Self::__Cr_clear_15c9c(this);
        if !__split_buffer_size_layout_0989::__front_cap(this as *mut __split_buffer_size_layout_0989).is_null() {
            allocator_traits::<allocator<unordered_map_9342>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0989::__get_allocator(this as *mut __split_buffer_size_layout_0989),
                __split_buffer_size_layout_0989::__front_cap(this as *mut __split_buffer_size_layout_0989),
                __split_buffer_size_layout_0989::capacity(this as *const __split_buffer_size_layout_0989),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<vector_Part> {
    #[inline]
    pub unsafe fn __Cr_clear_71a12(this: *mut Self) {
        Self::__destruct_at_end_vector_Part_ptr(
            this,
            __split_buffer_size_layout_dae2::begin(this as *mut __split_buffer_size_layout_dae2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_Part_ptr(this: *mut Self, __new_last: *mut vector_Part) {
        Self::__destruct_at_end_vector_Part_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_Part_ptr_false_type(
        this: *mut Self,
        __new_last: *mut vector_Part,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_dae2::end(this as *mut __split_buffer_size_layout_dae2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<vector_Part>>::destroy_vector_Part_0(
                *__split_buffer_size_layout_dae2::__get_allocator(this as *mut __split_buffer_size_layout_dae2),
                end,
            );
        }
        __split_buffer_size_layout_dae2::__set_sentinel(this as *mut __split_buffer_size_layout_dae2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_08ca5(this: *mut Self) {
        Self::__Cr_clear_71a12(this);
        if !__split_buffer_size_layout_dae2::__front_cap(this as *mut __split_buffer_size_layout_dae2).is_null() {
            allocator_traits::<allocator<vector_Part>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_dae2::__get_allocator(this as *mut __split_buffer_size_layout_dae2),
                __split_buffer_size_layout_dae2::__front_cap(this as *mut __split_buffer_size_layout_dae2),
                __split_buffer_size_layout_dae2::capacity(this as *const __split_buffer_size_layout_dae2),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<weak_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn __Cr_clear_ce862(this: *mut Self) {
        Self::__destruct_at_end_weak_ptr_NativeModule_ptr(
            this,
            __split_buffer_size_layout_5b47::begin(this as *mut __split_buffer_size_layout_5b47),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_weak_ptr_NativeModule_ptr(
        this: *mut Self,
        __new_last: *mut weak_ptr<NativeModule>,
    ) {
        Self::__destruct_at_end_weak_ptr_NativeModule_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_weak_ptr_NativeModule_ptr_false_type(
        this: *mut Self,
        __new_last: *mut weak_ptr<NativeModule>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5b47::end(this as *mut __split_buffer_size_layout_5b47);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_weak_ptr_NativeModule::destroy_weak_ptr_NativeModule_0(
                *__split_buffer_size_layout_5b47::__get_allocator(this as *mut __split_buffer_size_layout_5b47),
                end,
            );
        }
        __split_buffer_size_layout_5b47::__set_sentinel(this as *mut __split_buffer_size_layout_5b47, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a2907(this: *mut Self) {
        Self::__Cr_clear_ce862(this);
        if !__split_buffer_size_layout_5b47::__front_cap(this as *mut __split_buffer_size_layout_5b47).is_null() {
            allocator_traits_allocator_weak_ptr_NativeModule::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5b47::__get_allocator(this as *mut __split_buffer_size_layout_5b47),
                __split_buffer_size_layout_5b47::__front_cap(this as *mut __split_buffer_size_layout_5b47),
                __split_buffer_size_layout_5b47::capacity(this as *const __split_buffer_size_layout_5b47),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CompiledWasmModule> {
    #[inline]
    pub unsafe fn __Cr_clear_3159d(this: *mut Self) {
        Self::__destruct_at_end_CompiledWasmModule_ptr(
            this,
            __split_buffer_size_layout_f651::begin(this as *mut __split_buffer_size_layout_f651),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CompiledWasmModule_ptr(this: *mut Self, __new_last: *mut CompiledWasmModule) {
        Self::__destruct_at_end_CompiledWasmModule_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CompiledWasmModule_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CompiledWasmModule,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_f651::end(this as *mut __split_buffer_size_layout_f651);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CompiledWasmModule>>::destroy_CompiledWasmModule_0(
                *__split_buffer_size_layout_f651::__get_allocator(this as *mut __split_buffer_size_layout_f651),
                end,
            );
        }
        __split_buffer_size_layout_f651::__set_sentinel(this as *mut __split_buffer_size_layout_f651, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_727bc(this: *mut Self) {
        Self::__Cr_clear_3159d(this);
        if !__split_buffer_size_layout_f651::__front_cap(this as *mut __split_buffer_size_layout_f651).is_null() {
            allocator_traits::<allocator<CompiledWasmModule>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_f651::__get_allocator(this as *mut __split_buffer_size_layout_f651),
                __split_buffer_size_layout_f651::__front_cap(this as *mut __split_buffer_size_layout_f651),
                __split_buffer_size_layout_f651::capacity(this as *const __split_buffer_size_layout_f651),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CpuProfileDeoptInfo> {
    #[inline]
    pub unsafe fn __Cr_clear_ced97(this: *mut Self) {
        Self::__destruct_at_end_CpuProfileDeoptInfo_ptr(
            this,
            __split_buffer_size_layout_2e5a::begin(this as *mut __split_buffer_size_layout_2e5a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CpuProfileDeoptInfo_ptr(this: *mut Self, __new_last: *mut CpuProfileDeoptInfo) {
        Self::__destruct_at_end_CpuProfileDeoptInfo_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CpuProfileDeoptInfo_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CpuProfileDeoptInfo,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2e5a::end(this as *mut __split_buffer_size_layout_2e5a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::destroy_CpuProfileDeoptInfo_0(
                *__split_buffer_size_layout_2e5a::__get_allocator(this as *mut __split_buffer_size_layout_2e5a),
                end,
            );
        }
        __split_buffer_size_layout_2e5a::__set_sentinel(this as *mut __split_buffer_size_layout_2e5a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ecfb2(this: *mut Self) {
        Self::__Cr_clear_ced97(this);
        if !__split_buffer_size_layout_2e5a::__front_cap(this as *mut __split_buffer_size_layout_2e5a).is_null() {
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2e5a::__get_allocator(this as *mut __split_buffer_size_layout_2e5a),
                __split_buffer_size_layout_2e5a::__front_cap(this as *mut __split_buffer_size_layout_2e5a),
                __split_buffer_size_layout_2e5a::capacity(this as *const __split_buffer_size_layout_2e5a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<UniqueArray<i8>> {
    #[inline]
    pub unsafe fn __Cr_clear_01aaa(this: *mut Self) {
        Self::__destruct_at_end_UniqueArray_i8_ptr(
            this,
            __split_buffer_size_layout_9a64::begin(this as *mut __split_buffer_size_layout_9a64),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UniqueArray_i8_ptr(this: *mut Self, __new_last: *mut UniqueArray<i8>) {
        Self::__destruct_at_end_UniqueArray_i8_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_994c8(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_UniqueArray_i8_63a7__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_9a64::end(this as *mut __split_buffer_size_layout_9a64),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_UniqueArray_i8::construct_UniqueArray_i8_0(
                *__split_buffer_size_layout_9a64::__get_allocator(this as *mut __split_buffer_size_layout_9a64),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UniqueArray_i8_ptr_false_type(
        this: *mut Self,
        __new_last: *mut UniqueArray<i8>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9a64::end(this as *mut __split_buffer_size_layout_9a64);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_UniqueArray_i8::destroy_UniqueArray_i8_0(
                *__split_buffer_size_layout_9a64::__get_allocator(this as *mut __split_buffer_size_layout_9a64),
                end,
            );
        }
        __split_buffer_size_layout_9a64::__set_sentinel(this as *mut __split_buffer_size_layout_9a64, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d2b10(this: *mut Self) {
        Self::__Cr_clear_01aaa(this);
        if !__split_buffer_size_layout_9a64::__front_cap(this as *mut __split_buffer_size_layout_9a64).is_null() {
            allocator_traits_allocator_UniqueArray_i8::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9a64::__get_allocator(this as *mut __split_buffer_size_layout_9a64),
                __split_buffer_size_layout_9a64::__front_cap(this as *mut __split_buffer_size_layout_9a64),
                __split_buffer_size_layout_9a64::capacity(this as *const __split_buffer_size_layout_9a64),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Part> {
    #[inline]
    pub unsafe fn __Cr_clear_e1739(this: *mut Self) {
        Self::__destruct_at_end_Part_ptr(
            this,
            __Cr___split_buffer_size_layout_bd5b_0bd5b::begin(this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Part_ptr(this: *mut Self, __new_last: *mut Part) {
        Self::__destruct_at_end_Part_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Part_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Part,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_bd5b_0bd5b::end(this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Part>>::destroy_Part_0(
                *__Cr___split_buffer_size_layout_bd5b_0bd5b::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_bd5b_0bd5b::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_44e8d(this: *mut Self) {
        Self::__Cr_clear_e1739(this);
        if !__Cr___split_buffer_size_layout_bd5b_0bd5b::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
        )
        .is_null()
        {
            allocator_traits::<allocator<Part>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_bd5b_0bd5b::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
                ),
                __Cr___split_buffer_size_layout_bd5b_0bd5b::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
                ),
                __Cr___split_buffer_size_layout_bd5b_0bd5b::capacity(
                    this as *const __Cr___split_buffer_size_layout_bd5b_0bd5b,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PatternData> {
    #[inline]
    pub unsafe fn __Cr_clear_cf6ed(this: *mut Self) {
        Self::__destruct_at_end_PatternData_ptr(
            this,
            __split_buffer_size_layout_4d16::begin(this as *mut __split_buffer_size_layout_4d16),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PatternData_ptr(this: *mut Self, __new_last: *mut PatternData) {
        Self::__destruct_at_end_PatternData_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PatternData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PatternData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4d16::end(this as *mut __split_buffer_size_layout_4d16);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PatternData>>::destroy_PatternData_0(
                *__split_buffer_size_layout_4d16::__get_allocator(this as *mut __split_buffer_size_layout_4d16),
                end,
            );
        }
        __split_buffer_size_layout_4d16::__set_sentinel(this as *mut __split_buffer_size_layout_4d16, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_968e1(this: *mut Self) {
        Self::__Cr_clear_cf6ed(this);
        if !__split_buffer_size_layout_4d16::__front_cap(this as *mut __split_buffer_size_layout_4d16).is_null() {
            allocator_traits::<allocator<PatternData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4d16::__get_allocator(this as *mut __split_buffer_size_layout_4d16),
                __split_buffer_size_layout_4d16::__front_cap(this as *mut __split_buffer_size_layout_4d16),
                __split_buffer_size_layout_4d16::capacity(this as *const __split_buffer_size_layout_4d16),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PatternItem> {
    #[inline]
    pub unsafe fn __Cr_clear_5c7b8(this: *mut Self) {
        Self::__destruct_at_end_PatternItem_ptr(
            this,
            __split_buffer_size_layout_a7ff::begin(this as *mut __split_buffer_size_layout_a7ff),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PatternItem_ptr(this: *mut Self, __new_last: *mut PatternItem) {
        Self::__destruct_at_end_PatternItem_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PatternItem_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PatternItem,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a7ff::end(this as *mut __split_buffer_size_layout_a7ff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PatternItem>>::destroy_PatternItem_0(
                *__split_buffer_size_layout_a7ff::__get_allocator(this as *mut __split_buffer_size_layout_a7ff),
                end,
            );
        }
        __split_buffer_size_layout_a7ff::__set_sentinel(this as *mut __split_buffer_size_layout_a7ff, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f9989(this: *mut Self) {
        Self::__Cr_clear_5c7b8(this);
        if !__split_buffer_size_layout_a7ff::__front_cap(this as *mut __split_buffer_size_layout_a7ff).is_null() {
            allocator_traits::<allocator<PatternItem>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a7ff::__get_allocator(this as *mut __split_buffer_size_layout_a7ff),
                __split_buffer_size_layout_a7ff::__front_cap(this as *mut __split_buffer_size_layout_a7ff),
                __split_buffer_size_layout_a7ff::capacity(this as *const __split_buffer_size_layout_a7ff),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CodeCommentEntry> {
    #[inline]
    pub unsafe fn __Cr_clear_703ab(this: *mut Self) {
        Self::__destruct_at_end_CodeCommentEntry_ptr(
            this,
            __split_buffer_size_layout_afac::begin(this as *mut __split_buffer_size_layout_afac),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CodeCommentEntry_ptr(this: *mut Self, __new_last: *mut CodeCommentEntry) {
        Self::__destruct_at_end_CodeCommentEntry_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CodeCommentEntry_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CodeCommentEntry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_afac::end(this as *mut __split_buffer_size_layout_afac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CodeCommentEntry>>::destroy_CodeCommentEntry_0(
                *__split_buffer_size_layout_afac::__get_allocator(this as *mut __split_buffer_size_layout_afac),
                end,
            );
        }
        __split_buffer_size_layout_afac::__set_sentinel(this as *mut __split_buffer_size_layout_afac, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a08fd(this: *mut Self) {
        Self::__Cr_clear_703ab(this);
        if !__split_buffer_size_layout_afac::__front_cap(this as *mut __split_buffer_size_layout_afac).is_null() {
            allocator_traits::<allocator<CodeCommentEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_afac::__get_allocator(this as *mut __split_buffer_size_layout_afac),
                __split_buffer_size_layout_afac::__front_cap(this as *mut __split_buffer_size_layout_afac),
                __split_buffer_size_layout_afac::capacity(this as *const __split_buffer_size_layout_afac),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ContextWorklistPair> {
    #[inline]
    pub unsafe fn __Cr_clear_a0829(this: *mut Self) {
        Self::__destruct_at_end_ContextWorklistPair_ptr(
            this,
            __split_buffer_size_layout_809e::begin(this as *mut __split_buffer_size_layout_809e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ContextWorklistPair_ptr(this: *mut Self, __new_last: *mut ContextWorklistPair) {
        Self::__destruct_at_end_ContextWorklistPair_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ContextWorklistPair_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ContextWorklistPair,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_809e::end(this as *mut __split_buffer_size_layout_809e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ContextWorklistPair>>::destroy_ContextWorklistPair_0(
                *__split_buffer_size_layout_809e::__get_allocator(this as *mut __split_buffer_size_layout_809e),
                end,
            );
        }
        __split_buffer_size_layout_809e::__set_sentinel(this as *mut __split_buffer_size_layout_809e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63bd9(this: *mut Self) {
        Self::__Cr_clear_a0829(this);
        if !__split_buffer_size_layout_809e::__front_cap(this as *mut __split_buffer_size_layout_809e).is_null() {
            allocator_traits::<allocator<ContextWorklistPair>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_809e::__get_allocator(this as *mut __split_buffer_size_layout_809e),
                __split_buffer_size_layout_809e::__front_cap(this as *mut __split_buffer_size_layout_809e),
                __split_buffer_size_layout_809e::capacity(this as *const __split_buffer_size_layout_809e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CoverageFunction> {
    #[inline]
    pub unsafe fn __Cr_clear_5de7b(this: *mut Self) {
        Self::__destruct_at_end_CoverageFunction_ptr(
            this,
            __split_buffer_size_layout_1c9b::begin(this as *mut __split_buffer_size_layout_1c9b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CoverageFunction_ptr(this: *mut Self, __new_last: *mut CoverageFunction) {
        Self::__destruct_at_end_CoverageFunction_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CoverageFunction_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CoverageFunction,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1c9b::end(this as *mut __split_buffer_size_layout_1c9b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CoverageFunction>>::destroy_CoverageFunction_0(
                *__split_buffer_size_layout_1c9b::__get_allocator(this as *mut __split_buffer_size_layout_1c9b),
                end,
            );
        }
        __split_buffer_size_layout_1c9b::__set_sentinel(this as *mut __split_buffer_size_layout_1c9b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_142a3(this: *mut Self) {
        Self::__Cr_clear_5de7b(this);
        if !__split_buffer_size_layout_1c9b::__front_cap(this as *mut __split_buffer_size_layout_1c9b).is_null() {
            allocator_traits::<allocator<CoverageFunction>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1c9b::__get_allocator(this as *mut __split_buffer_size_layout_1c9b),
                __split_buffer_size_layout_1c9b::__front_cap(this as *mut __split_buffer_size_layout_1c9b),
                __split_buffer_size_layout_1c9b::capacity(this as *const __split_buffer_size_layout_1c9b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CoverageScript> {
    #[inline]
    pub unsafe fn __Cr_clear_90d02(this: *mut Self) {
        Self::__destruct_at_end_CoverageScript_ptr(
            this,
            __split_buffer_size_layout_9810::begin(this as *mut __split_buffer_size_layout_9810),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CoverageScript_ptr(this: *mut Self, __new_last: *mut CoverageScript) {
        Self::__destruct_at_end_CoverageScript_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CoverageScript_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CoverageScript,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9810::end(this as *mut __split_buffer_size_layout_9810);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CoverageScript>>::destroy_CoverageScript_0(
                *__split_buffer_size_layout_9810::__get_allocator(this as *mut __split_buffer_size_layout_9810),
                end,
            );
        }
        __split_buffer_size_layout_9810::__set_sentinel(this as *mut __split_buffer_size_layout_9810, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2ab13(this: *mut Self) {
        Self::__Cr_clear_90d02(this);
        if !__split_buffer_size_layout_9810::__front_cap(this as *mut __split_buffer_size_layout_9810).is_null() {
            allocator_traits::<allocator<CoverageScript>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9810::__get_allocator(this as *mut __split_buffer_size_layout_9810),
                __split_buffer_size_layout_9810::__front_cap(this as *mut __split_buffer_size_layout_9810),
                __split_buffer_size_layout_9810::capacity(this as *const __split_buffer_size_layout_9810),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement> {
    #[inline]
    pub unsafe fn __Cr_clear_2df70(this: *mut Self) {
        Self::__destruct_at_end_ContextChainElement_ptr(
            this,
            __split_buffer_size_layout_3e7f::begin(this as *mut __split_buffer_size_layout_3e7f),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ContextChainElement_ptr(
        this: *mut Self,
        __new_last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        Self::__destruct_at_end_ContextChainElement_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ContextChainElement_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3e7f::end(this as *mut __split_buffer_size_layout_3e7f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::destroy_ContextChainElement_0(*__split_buffer_size_layout_3e7f::__get_allocator(this as *mut __split_buffer_size_layout_3e7f), end);
        }
        __split_buffer_size_layout_3e7f::__set_sentinel(this as *mut __split_buffer_size_layout_3e7f, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3653d(this: *mut Self) {
        Self::__Cr_clear_2df70(this);
        if !__split_buffer_size_layout_3e7f::__front_cap(this as *mut __split_buffer_size_layout_3e7f).is_null() {
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::__Cr_deallocate_T_T_usize_3a201(__split_buffer_size_layout_3e7f::__get_allocator(this as *mut __split_buffer_size_layout_3e7f), __split_buffer_size_layout_3e7f::__front_cap(this as *mut __split_buffer_size_layout_3e7f), __split_buffer_size_layout_3e7f::capacity(this as *const __split_buffer_size_layout_3e7f));
        }
    }
}

impl __Cr___split_buffer_03b59<DeferredFinalizationJobData> {
    #[inline]
    pub unsafe fn __Cr_clear_b077b(this: *mut Self) {
        Self::__destruct_at_end_DeferredFinalizationJobData_ptr(
            this,
            __split_buffer_size_layout_a6a0::begin(this as *mut __split_buffer_size_layout_a6a0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DeferredFinalizationJobData_ptr(
        this: *mut Self,
        __new_last: *mut DeferredFinalizationJobData,
    ) {
        Self::__destruct_at_end_DeferredFinalizationJobData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DeferredFinalizationJobData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DeferredFinalizationJobData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a6a0::end(this as *mut __split_buffer_size_layout_a6a0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DeferredFinalizationJobData>>::destroy_DeferredFinalizationJobData_0(
                *__split_buffer_size_layout_a6a0::__get_allocator(this as *mut __split_buffer_size_layout_a6a0),
                end,
            );
        }
        __split_buffer_size_layout_a6a0::__set_sentinel(this as *mut __split_buffer_size_layout_a6a0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8879f(this: *mut Self) {
        Self::__Cr_clear_b077b(this);
        if !__split_buffer_size_layout_a6a0::__front_cap(this as *mut __split_buffer_size_layout_a6a0).is_null() {
            allocator_traits::<allocator<DeferredFinalizationJobData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a6a0::__get_allocator(this as *mut __split_buffer_size_layout_a6a0),
                __split_buffer_size_layout_a6a0::__front_cap(this as *mut __split_buffer_size_layout_a6a0),
                __split_buffer_size_layout_a6a0::capacity(this as *const __split_buffer_size_layout_a6a0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn __Cr_clear_a785f(this: *mut Self) {
        Self::__destruct_at_end_PooledVirtualMemory_ptr(
            this,
            __split_buffer_size_layout_0763::begin(this as *mut __split_buffer_size_layout_0763),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledVirtualMemory_ptr(
        this: *mut Self,
        __new_last: *mut MemoryPool_PooledVirtualMemory,
    ) {
        Self::__destruct_at_end_PooledVirtualMemory_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_a2fd(
        this: *mut Self,
        mut __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_1b45__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_0763::end(this as *mut __split_buffer_size_layout_0763),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(
                *__split_buffer_size_layout_0763::__get_allocator(this as *mut __split_buffer_size_layout_0763),
                tx.__pos_,
                move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_deref_const_9ff97(
                    &raw const __first,
                ),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_inc_ce03f(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledVirtualMemory_ptr_false_type(
        this: *mut Self,
        __new_last: *mut MemoryPool_PooledVirtualMemory,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0763::end(this as *mut __split_buffer_size_layout_0763);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::destroy_PooledVirtualMemory_0(
                *__split_buffer_size_layout_0763::__get_allocator(this as *mut __split_buffer_size_layout_0763),
                end,
            );
        }
        __split_buffer_size_layout_0763::__set_sentinel(this as *mut __split_buffer_size_layout_0763, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e5d0d(this: *mut Self) {
        Self::__Cr_clear_a785f(this);
        if !__split_buffer_size_layout_0763::__front_cap(this as *mut __split_buffer_size_layout_0763).is_null() {
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0763::__get_allocator(this as *mut __split_buffer_size_layout_0763),
                __split_buffer_size_layout_0763::__front_cap(this as *mut __split_buffer_size_layout_0763),
                __split_buffer_size_layout_0763::capacity(this as *const __split_buffer_size_layout_0763),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PerClientSafepointData> {
    #[inline]
    pub unsafe fn __Cr_clear_35b86(this: *mut Self) {
        Self::__destruct_at_end_PerClientSafepointData_ptr(
            this,
            __split_buffer_size_layout_289c::begin(this as *mut __split_buffer_size_layout_289c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PerClientSafepointData_ptr(
        this: *mut Self,
        __new_last: *mut PerClientSafepointData,
    ) {
        Self::__destruct_at_end_PerClientSafepointData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PerClientSafepointData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PerClientSafepointData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_289c::end(this as *mut __split_buffer_size_layout_289c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PerClientSafepointData>>::destroy_PerClientSafepointData_0(
                *__split_buffer_size_layout_289c::__get_allocator(this as *mut __split_buffer_size_layout_289c),
                end,
            );
        }
        __split_buffer_size_layout_289c::__set_sentinel(this as *mut __split_buffer_size_layout_289c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_445f6(this: *mut Self) {
        Self::__Cr_clear_35b86(this);
        if !__split_buffer_size_layout_289c::__front_cap(this as *mut __split_buffer_size_layout_289c).is_null() {
            allocator_traits::<allocator<PerClientSafepointData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_289c::__get_allocator(this as *mut __split_buffer_size_layout_289c),
                __split_buffer_size_layout_289c::__front_cap(this as *mut __split_buffer_size_layout_289c),
                __split_buffer_size_layout_289c::capacity(this as *const __split_buffer_size_layout_289c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PooledPage> {
    #[inline]
    pub unsafe fn __Cr_clear_57a0e(this: *mut Self) {
        Self::__destruct_at_end_PooledPage_ptr(
            this,
            __split_buffer_size_layout_3a54::begin(this as *mut __split_buffer_size_layout_3a54),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledPage_ptr(this: *mut Self, __new_last: *mut PooledPage) {
        Self::__destruct_at_end_PooledPage_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_e4fc(
        this: *mut Self,
        mut __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_PooledPage_0b7f__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_3a54::end(this as *mut __split_buffer_size_layout_3a54),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(
                *__split_buffer_size_layout_3a54::__get_allocator(this as *mut __split_buffer_size_layout_3a54),
                tx.__pos_,
                move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_inc_ce03f(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledPage_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PooledPage,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3a54::end(this as *mut __split_buffer_size_layout_3a54);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PooledPage>>::destroy_PooledPage_0(
                *__split_buffer_size_layout_3a54::__get_allocator(this as *mut __split_buffer_size_layout_3a54),
                end,
            );
        }
        __split_buffer_size_layout_3a54::__set_sentinel(this as *mut __split_buffer_size_layout_3a54, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_52ed2(this: *mut Self) {
        Self::__Cr_clear_57a0e(this);
        if !__split_buffer_size_layout_3a54::__front_cap(this as *mut __split_buffer_size_layout_3a54).is_null() {
            allocator_traits::<allocator<PooledPage>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3a54::__get_allocator(this as *mut __split_buffer_size_layout_3a54),
                __split_buffer_size_layout_3a54::__front_cap(this as *mut __split_buffer_size_layout_3a54),
                __split_buffer_size_layout_3a54::capacity(this as *const __split_buffer_size_layout_3a54),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk> {
    #[inline]
    pub unsafe fn __Cr_clear_f5bad(this: *mut Self) {
        Self::__Cr___destruct_at_end_Chunk_ptr_da270(
            this,
            __split_buffer_size_layout_e3e8::begin(this as *mut __split_buffer_size_layout_e3e8),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_da270(
        this: *mut Self,
        __new_last: *mut Utf8ExternalStreamingStream_Chunk,
    ) {
        Self::__Cr___destruct_at_end_Chunk_ptr_false_type_ec707(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_false_type_ec707(
        this: *mut Self,
        __new_last: *mut Utf8ExternalStreamingStream_Chunk,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e3e8::end(this as *mut __split_buffer_size_layout_e3e8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::destroy_Chunk_0(
                *__split_buffer_size_layout_e3e8::__get_allocator(this as *mut __split_buffer_size_layout_e3e8),
                end,
            );
        }
        __split_buffer_size_layout_e3e8::__set_sentinel(this as *mut __split_buffer_size_layout_e3e8, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fe20f(this: *mut Self) {
        Self::__Cr_clear_f5bad(this);
        if !__split_buffer_size_layout_e3e8::__front_cap(this as *mut __split_buffer_size_layout_e3e8).is_null() {
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e3e8::__get_allocator(this as *mut __split_buffer_size_layout_e3e8),
                __split_buffer_size_layout_e3e8::__front_cap(this as *mut __split_buffer_size_layout_e3e8),
                __split_buffer_size_layout_e3e8::capacity(this as *const __split_buffer_size_layout_e3e8),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<VirtualMemory> {
    #[inline]
    pub unsafe fn __Cr_clear_a6257(this: *mut Self) {
        Self::__destruct_at_end_VirtualMemory_ptr(
            this,
            __split_buffer_size_layout_125b::begin(this as *mut __split_buffer_size_layout_125b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VirtualMemory_ptr(this: *mut Self, __new_last: *mut VirtualMemory) {
        Self::__destruct_at_end_VirtualMemory_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VirtualMemory_ptr_false_type(
        this: *mut Self,
        __new_last: *mut VirtualMemory,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_125b::end(this as *mut __split_buffer_size_layout_125b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VirtualMemory>>::destroy_VirtualMemory_0(
                *__split_buffer_size_layout_125b::__get_allocator(this as *mut __split_buffer_size_layout_125b),
                end,
            );
        }
        __split_buffer_size_layout_125b::__set_sentinel(this as *mut __split_buffer_size_layout_125b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6ebfe(this: *mut Self) {
        Self::__Cr_clear_a6257(this);
        if !__split_buffer_size_layout_125b::__front_cap(this as *mut __split_buffer_size_layout_125b).is_null() {
            allocator_traits::<allocator<VirtualMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_125b::__get_allocator(this as *mut __split_buffer_size_layout_125b),
                __split_buffer_size_layout_125b::__front_cap(this as *mut __split_buffer_size_layout_125b),
                __split_buffer_size_layout_125b::capacity(this as *const __split_buffer_size_layout_125b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes> {
    #[inline]
    pub unsafe fn __Cr_clear_83e0a(this: *mut Self) {
        Self::__destruct_at_end_LoopUsedNodes_ptr(
            this,
            __split_buffer_size_layout_53b2::begin(this as *mut __split_buffer_size_layout_53b2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LoopUsedNodes_ptr(
        this: *mut Self,
        __new_last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) {
        Self::__destruct_at_end_LoopUsedNodes_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LoopUsedNodes_ptr_false_type(
        this: *mut Self,
        __new_last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_53b2::end(this as *mut __split_buffer_size_layout_53b2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::destroy_LoopUsedNodes_0(
                *__split_buffer_size_layout_53b2::__get_allocator(this as *mut __split_buffer_size_layout_53b2),
                end,
            );
        }
        __split_buffer_size_layout_53b2::__set_sentinel(this as *mut __split_buffer_size_layout_53b2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b74e5(this: *mut Self) {
        Self::__Cr_clear_83e0a(this);
        if !__split_buffer_size_layout_53b2::__front_cap(this as *mut __split_buffer_size_layout_53b2).is_null() {
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_53b2::__get_allocator(this as *mut __split_buffer_size_layout_53b2),
                __split_buffer_size_layout_53b2::__front_cap(this as *mut __split_buffer_size_layout_53b2),
                __split_buffer_size_layout_53b2::capacity(this as *const __split_buffer_size_layout_53b2),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder> {
    #[inline]
    pub unsafe fn __Cr_clear_1ffe1(this: *mut Self) {
        Self::__destruct_at_end_EntryBuilder_ptr(
            this,
            __split_buffer_size_layout_3df8::begin(this as *mut __split_buffer_size_layout_3df8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EntryBuilder_ptr(
        this: *mut Self,
        __new_last: *mut DebugSideTableBuilder_EntryBuilder,
    ) {
        Self::__destruct_at_end_EntryBuilder_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EntryBuilder_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DebugSideTableBuilder_EntryBuilder,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3df8::end(this as *mut __split_buffer_size_layout_3df8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::destroy_EntryBuilder_ptr(
                *__split_buffer_size_layout_3df8::__get_allocator(this as *mut __split_buffer_size_layout_3df8),
                end,
            );
        }
        __split_buffer_size_layout_3df8::__set_sentinel(this as *mut __split_buffer_size_layout_3df8, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_346c3(this: *mut Self) {
        Self::__Cr_clear_1ffe1(this);
        if !__split_buffer_size_layout_3df8::__front_cap(this as *mut __split_buffer_size_layout_3df8).is_null() {
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3df8::__get_allocator(this as *mut __split_buffer_size_layout_3df8),
                __split_buffer_size_layout_3df8::__front_cap(this as *mut __split_buffer_size_layout_3df8),
                __split_buffer_size_layout_3df8::capacity(this as *const __split_buffer_size_layout_3df8),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<WeakScriptHandle> {
    #[inline]
    pub unsafe fn __Cr_clear_2b60c(this: *mut Self) {
        Self::__destruct_at_end_WeakScriptHandle_ptr(
            this,
            __split_buffer_size_layout_b226::begin(this as *mut __split_buffer_size_layout_b226),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WeakScriptHandle_ptr(this: *mut Self, __new_last: *mut WeakScriptHandle) {
        Self::__destruct_at_end_WeakScriptHandle_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WeakScriptHandle_ptr_false_type(
        this: *mut Self,
        __new_last: *mut WeakScriptHandle,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b226::end(this as *mut __split_buffer_size_layout_b226);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<WeakScriptHandle>>::destroy_WeakScriptHandle_0(
                *__split_buffer_size_layout_b226::__get_allocator(this as *mut __split_buffer_size_layout_b226),
                end,
            );
        }
        __split_buffer_size_layout_b226::__set_sentinel(this as *mut __split_buffer_size_layout_b226, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_10f47(this: *mut Self) {
        Self::__Cr_clear_2b60c(this);
        if !__split_buffer_size_layout_b226::__front_cap(this as *mut __split_buffer_size_layout_b226).is_null() {
            allocator_traits::<allocator<WeakScriptHandle>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b226::__get_allocator(this as *mut __split_buffer_size_layout_b226),
                __split_buffer_size_layout_b226::__front_cap(this as *mut __split_buffer_size_layout_b226),
                __split_buffer_size_layout_b226::capacity(this as *const __split_buffer_size_layout_b226),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>> {
    #[inline]
    pub unsafe fn __Cr_clear_29f80(this: *mut Self) {
        Self::__destruct_at_end_NameMap_ptr(
            this,
            __split_buffer_size_layout_9ef1::begin(this as *mut __split_buffer_size_layout_9ef1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_NameMap_ptr(this: *mut Self, __new_last: *mut AdaptiveMap<WireBytesRef>) {
        Self::__destruct_at_end_NameMap_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_9151c(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_NameMap_f284__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_9ef1::end(this as *mut __split_buffer_size_layout_9ef1),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_NameMap::construct_NameMap_0(
                *__split_buffer_size_layout_9ef1::__get_allocator(this as *mut __split_buffer_size_layout_9ef1),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_NameMap_ptr_false_type(
        this: *mut Self,
        __new_last: *mut AdaptiveMap<WireBytesRef>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9ef1::end(this as *mut __split_buffer_size_layout_9ef1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_NameMap::destroy_NameMap_0(
                *__split_buffer_size_layout_9ef1::__get_allocator(this as *mut __split_buffer_size_layout_9ef1),
                end,
            );
        }
        __split_buffer_size_layout_9ef1::__set_sentinel(this as *mut __split_buffer_size_layout_9ef1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b13ee(this: *mut Self) {
        Self::__Cr_clear_29f80(this);
        if !__split_buffer_size_layout_9ef1::__front_cap(this as *mut __split_buffer_size_layout_9ef1).is_null() {
            allocator_traits_allocator_NameMap::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9ef1::__get_allocator(this as *mut __split_buffer_size_layout_9ef1),
                __split_buffer_size_layout_9ef1::__front_cap(this as *mut __split_buffer_size_layout_9ef1),
                __split_buffer_size_layout_9ef1::capacity(this as *const __split_buffer_size_layout_9ef1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode> {
    #[inline]
    pub unsafe fn __Cr_clear_f7b01(this: *mut Self) {
        Self::__destruct_at_end_CachedDebuggingCode_ptr(
            this,
            __split_buffer_size_layout_f3c9::begin(this as *mut __split_buffer_size_layout_f3c9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CachedDebuggingCode_ptr(
        this: *mut Self,
        __new_last: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        Self::__destruct_at_end_CachedDebuggingCode_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_3955(
        this: *mut Self,
        __first: move_iterator<*mut DebugInfoImpl_CachedDebuggingCode>,
        __last: move_iterator<*mut DebugInfoImpl_CachedDebuggingCode>,
    ) {
        Self::__construct_at_end_with_size_b286(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<DebugInfoImpl_CachedDebuggingCode>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_b286(
        this: *mut Self,
        mut __first: move_iterator<*mut DebugInfoImpl_CachedDebuggingCode>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_f9c1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_f3c9::end(this as *mut __split_buffer_size_layout_f3c9),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(
                *__split_buffer_size_layout_f3c9::__get_allocator(this as *mut __split_buffer_size_layout_f3c9),
                tx.__pos_,
                move_iterator::<*mut DebugInfoImpl_CachedDebuggingCode>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut DebugInfoImpl_CachedDebuggingCode>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CachedDebuggingCode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DebugInfoImpl_CachedDebuggingCode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_f3c9::end(this as *mut __split_buffer_size_layout_f3c9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::destroy_CachedDebuggingCode_0(
                *__split_buffer_size_layout_f3c9::__get_allocator(this as *mut __split_buffer_size_layout_f3c9),
                end,
            );
        }
        __split_buffer_size_layout_f3c9::__set_sentinel(this as *mut __split_buffer_size_layout_f3c9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7ddfa(this: *mut Self) {
        Self::__Cr_clear_f7b01(this);
        if !__split_buffer_size_layout_f3c9::__front_cap(this as *mut __split_buffer_size_layout_f3c9).is_null() {
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_f3c9::__get_allocator(this as *mut __split_buffer_size_layout_f3c9),
                __split_buffer_size_layout_f3c9::__front_cap(this as *mut __split_buffer_size_layout_f3c9),
                __split_buffer_size_layout_f3c9::capacity(this as *const __split_buffer_size_layout_f3c9),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_CachedDebuggingCode(this: *mut Self, __args: *mut DebugInfoImpl_CachedDebuggingCode) {
        let mut end = __split_buffer_size_layout_f3c9::end(this as *mut __split_buffer_size_layout_f3c9);
        if __split_buffer_size_layout_f3c9::__back_spare(this as *const __split_buffer_size_layout_f3c9) == 0 {
            if __split_buffer_size_layout_f3c9::__front_spare(this as *const __split_buffer_size_layout_f3c9) > 0 {
                let mut d =
                    __split_buffer_size_layout_f3c9::__front_spare(this as *const __split_buffer_size_layout_f3c9)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__bc55(
                    __split_buffer_size_layout_f3c9::begin(this as *mut __split_buffer_size_layout_f3c9),
                    end,
                    __split_buffer_size_layout_f3c9::begin(this as *mut __split_buffer_size_layout_f3c9)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_f3c9::__set_valid_range(
                    this as *mut __split_buffer_size_layout_f3c9,
                    __split_buffer_size_layout_f3c9::begin(this as *mut __split_buffer_size_layout_f3c9)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_f3c9::capacity(
                        this as *const __split_buffer_size_layout_f3c9,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_f3c9::__get_allocator(this as *mut __split_buffer_size_layout_f3c9),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_3955(
                    t,
                    move_iterator::<*mut DebugInfoImpl_CachedDebuggingCode>::new(
                        __split_buffer_size_layout_f3c9::begin(this as *mut __split_buffer_size_layout_f3c9),
                    ),
                    move_iterator::<*mut DebugInfoImpl_CachedDebuggingCode>::new(end),
                );
                __split_buffer_size_layout_f3c9::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_f3c9,
                    t as *mut __split_buffer_size_layout_f3c9,
                );
            }
        }
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(
            *__split_buffer_size_layout_f3c9::__get_allocator(this as *mut __split_buffer_size_layout_f3c9),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f3c9::__set_sentinel(this as *mut __split_buffer_size_layout_f3c9, end);
    }
}

impl __Cr___split_buffer_03b59<DebugSideTable_Entry> {
    #[inline]
    pub unsafe fn __Cr_clear_2ea13(this: *mut Self) {
        Self::__Cr___destruct_at_end_Entry_ptr_59d65(
            this,
            __split_buffer_size_layout_04bf::begin(this as *mut __split_buffer_size_layout_04bf),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_59d65(this: *mut Self, __new_last: *mut DebugSideTable_Entry) {
        Self::__Cr___destruct_at_end_Entry_ptr_false_type_82a4a(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_false_type_82a4a(
        this: *mut Self,
        __new_last: *mut DebugSideTable_Entry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_04bf::end(this as *mut __split_buffer_size_layout_04bf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_6dcad(*__split_buffer_size_layout_04bf::__get_allocator(this as *mut __split_buffer_size_layout_04bf), end);
        }
        __split_buffer_size_layout_04bf::__set_sentinel(this as *mut __split_buffer_size_layout_04bf, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4ee30(this: *mut Self) {
        Self::__Cr_clear_2ea13(this);
        if !__split_buffer_size_layout_04bf::__front_cap(this as *mut __split_buffer_size_layout_04bf).is_null() {
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_04bf::__get_allocator(this as *mut __split_buffer_size_layout_04bf),
                __split_buffer_size_layout_04bf::__front_cap(this as *mut __split_buffer_size_layout_04bf),
                __split_buffer_size_layout_04bf::capacity(this as *const __split_buffer_size_layout_04bf),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DeserializationUnit> {
    #[inline]
    pub unsafe fn __Cr_clear_b9e1a(this: *mut Self) {
        Self::__destruct_at_end_DeserializationUnit_ptr(
            this,
            __split_buffer_size_layout_5ee9::begin(this as *mut __split_buffer_size_layout_5ee9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DeserializationUnit_ptr(this: *mut Self, __new_last: *mut DeserializationUnit) {
        Self::__destruct_at_end_DeserializationUnit_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_7fd0(
        this: *mut Self,
        mut __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_f156__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_5ee9::end(this as *mut __split_buffer_size_layout_5ee9),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(
                *__split_buffer_size_layout_5ee9::__get_allocator(this as *mut __split_buffer_size_layout_5ee9),
                tx.__pos_,
                move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_inc_ce03f(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DeserializationUnit_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DeserializationUnit,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5ee9::end(this as *mut __split_buffer_size_layout_5ee9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DeserializationUnit>>::destroy_DeserializationUnit_0(
                *__split_buffer_size_layout_5ee9::__get_allocator(this as *mut __split_buffer_size_layout_5ee9),
                end,
            );
        }
        __split_buffer_size_layout_5ee9::__set_sentinel(this as *mut __split_buffer_size_layout_5ee9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c24f5(this: *mut Self) {
        Self::__Cr_clear_b9e1a(this);
        if !__split_buffer_size_layout_5ee9::__front_cap(this as *mut __split_buffer_size_layout_5ee9).is_null() {
            allocator_traits::<allocator<DeserializationUnit>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5ee9::__get_allocator(this as *mut __split_buffer_size_layout_5ee9),
                __split_buffer_size_layout_5ee9::__front_cap(this as *mut __split_buffer_size_layout_5ee9),
                __split_buffer_size_layout_5ee9::capacity(this as *const __split_buffer_size_layout_5ee9),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<UnpublishedWasmCode> {
    #[inline]
    pub unsafe fn __Cr_clear_7ee3a(this: *mut Self) {
        Self::__destruct_at_end_UnpublishedWasmCode_ptr(
            this,
            __split_buffer_size_layout_3769::begin(this as *mut __split_buffer_size_layout_3769),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UnpublishedWasmCode_ptr(this: *mut Self, __new_last: *mut UnpublishedWasmCode) {
        Self::__destruct_at_end_UnpublishedWasmCode_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_6b2a(
        this: *mut Self,
        mut __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_f2d4__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_3769::end(this as *mut __split_buffer_size_layout_3769),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(
                *__split_buffer_size_layout_3769::__get_allocator(this as *mut __split_buffer_size_layout_3769),
                tx.__pos_,
                move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_inc_ce03f(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UnpublishedWasmCode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut UnpublishedWasmCode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3769::end(this as *mut __split_buffer_size_layout_3769);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<UnpublishedWasmCode>>::destroy_UnpublishedWasmCode_0(
                *__split_buffer_size_layout_3769::__get_allocator(this as *mut __split_buffer_size_layout_3769),
                end,
            );
        }
        __split_buffer_size_layout_3769::__set_sentinel(this as *mut __split_buffer_size_layout_3769, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c3a9e(this: *mut Self) {
        Self::__Cr_clear_7ee3a(this);
        if !__split_buffer_size_layout_3769::__front_cap(this as *mut __split_buffer_size_layout_3769).is_null() {
            allocator_traits::<allocator<UnpublishedWasmCode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3769::__get_allocator(this as *mut __split_buffer_size_layout_3769),
                __split_buffer_size_layout_3769::__front_cap(this as *mut __split_buffer_size_layout_3769),
                __split_buffer_size_layout_3769::capacity(this as *const __split_buffer_size_layout_3769),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<WasmCompilationResult> {
    #[inline]
    pub unsafe fn __Cr_clear_b8a77(this: *mut Self) {
        Self::__destruct_at_end_WasmCompilationResult_ptr(
            this,
            __split_buffer_size_layout_04cf::begin(this as *mut __split_buffer_size_layout_04cf),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WasmCompilationResult_ptr(this: *mut Self, __new_last: *mut WasmCompilationResult) {
        Self::__destruct_at_end_WasmCompilationResult_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WasmCompilationResult_ptr_false_type(
        this: *mut Self,
        __new_last: *mut WasmCompilationResult,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_04cf::end(this as *mut __split_buffer_size_layout_04cf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<WasmCompilationResult>>::destroy_WasmCompilationResult_0(
                *__split_buffer_size_layout_04cf::__get_allocator(this as *mut __split_buffer_size_layout_04cf),
                end,
            );
        }
        __split_buffer_size_layout_04cf::__set_sentinel(this as *mut __split_buffer_size_layout_04cf, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_44a55(this: *mut Self) {
        Self::__Cr_clear_b8a77(this);
        if !__split_buffer_size_layout_04cf::__front_cap(this as *mut __split_buffer_size_layout_04cf).is_null() {
            allocator_traits::<allocator<WasmCompilationResult>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_04cf::__get_allocator(this as *mut __split_buffer_size_layout_04cf),
                __split_buffer_size_layout_04cf::__front_cap(this as *mut __split_buffer_size_layout_04cf),
                __split_buffer_size_layout_04cf::capacity(this as *const __split_buffer_size_layout_04cf),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ExportData> {
    #[inline]
    pub unsafe fn __Cr_clear_35dca(this: *mut Self) {
        Self::__destruct_at_end_ExportData_ptr(
            this,
            __split_buffer_size_layout_bfaa::begin(this as *mut __split_buffer_size_layout_bfaa),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExportData_ptr(this: *mut Self, __new_last: *mut ExportData) {
        Self::__destruct_at_end_ExportData_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExportData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ExportData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_bfaa::end(this as *mut __split_buffer_size_layout_bfaa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ExportData>>::destroy_ExportData_0(
                *__split_buffer_size_layout_bfaa::__get_allocator(this as *mut __split_buffer_size_layout_bfaa),
                end,
            );
        }
        __split_buffer_size_layout_bfaa::__set_sentinel(this as *mut __split_buffer_size_layout_bfaa, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7d0c2(this: *mut Self) {
        Self::__Cr_clear_35dca(this);
        if !__split_buffer_size_layout_bfaa::__front_cap(this as *mut __split_buffer_size_layout_bfaa).is_null() {
            allocator_traits::<allocator<ExportData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_bfaa::__get_allocator(this as *mut __split_buffer_size_layout_bfaa),
                __split_buffer_size_layout_bfaa::__front_cap(this as *mut __split_buffer_size_layout_bfaa),
                __split_buffer_size_layout_bfaa::capacity(this as *const __split_buffer_size_layout_bfaa),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry> {
    #[inline]
    pub unsafe fn __Cr_clear_74c54(this: *mut Self) {
        Self::__destruct_at_end_DelayedEntry_ptr(
            this,
            __split_buffer_size_layout_99f0::begin(this as *mut __split_buffer_size_layout_99f0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DelayedEntry_ptr(
        this: *mut Self,
        __new_last: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) {
        Self::__destruct_at_end_DelayedEntry_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DelayedEntry_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DefaultForegroundTaskRunner_DelayedEntry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_99f0::end(this as *mut __split_buffer_size_layout_99f0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::destroy_DelayedEntry_0(
                *__split_buffer_size_layout_99f0::__get_allocator(this as *mut __split_buffer_size_layout_99f0),
                end,
            );
        }
        __split_buffer_size_layout_99f0::__set_sentinel(this as *mut __split_buffer_size_layout_99f0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d59d8(this: *mut Self) {
        Self::__Cr_clear_74c54(this);
        if !__split_buffer_size_layout_99f0::__front_cap(this as *mut __split_buffer_size_layout_99f0).is_null() {
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_99f0::__get_allocator(this as *mut __split_buffer_size_layout_99f0),
                __split_buffer_size_layout_99f0::__front_cap(this as *mut __split_buffer_size_layout_99f0),
                __split_buffer_size_layout_99f0::capacity(this as *const __split_buffer_size_layout_99f0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<EntryMirror> {
    #[inline]
    pub unsafe fn __Cr_clear_7dd67(this: *mut Self) {
        Self::__destruct_at_end_EntryMirror_ptr(
            this,
            __split_buffer_size_layout_8d36::begin(this as *mut __split_buffer_size_layout_8d36),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EntryMirror_ptr(this: *mut Self, __new_last: *mut EntryMirror) {
        Self::__destruct_at_end_EntryMirror_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EntryMirror_ptr_false_type(
        this: *mut Self,
        __new_last: *mut EntryMirror,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8d36::end(this as *mut __split_buffer_size_layout_8d36);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<EntryMirror>>::destroy_EntryMirror_0(
                *__split_buffer_size_layout_8d36::__get_allocator(this as *mut __split_buffer_size_layout_8d36),
                end,
            );
        }
        __split_buffer_size_layout_8d36::__set_sentinel(this as *mut __split_buffer_size_layout_8d36, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_77bd0(this: *mut Self) {
        Self::__Cr_clear_7dd67(this);
        if !__split_buffer_size_layout_8d36::__front_cap(this as *mut __split_buffer_size_layout_8d36).is_null() {
            allocator_traits::<allocator<EntryMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8d36::__get_allocator(this as *mut __split_buffer_size_layout_8d36),
                __split_buffer_size_layout_8d36::__front_cap(this as *mut __split_buffer_size_layout_8d36),
                __split_buffer_size_layout_8d36::capacity(this as *const __split_buffer_size_layout_8d36),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DisassemblyChunk> {
    #[inline]
    pub unsafe fn __Cr_clear_40a08(this: *mut Self) {
        Self::__destruct_at_end_DisassemblyChunk_ptr(
            this,
            __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::begin(
                this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DisassemblyChunk_ptr(this: *mut Self, __new_last: *mut DisassemblyChunk) {
        Self::__destruct_at_end_DisassemblyChunk_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_1c6e3(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_DisassemblyChunk_2e23__ConstructTransaction::new(
            this,
            __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::end(
                this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DisassemblyChunk>>::construct_DisassemblyChunk_0(
                *__Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
                ),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DisassemblyChunk_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DisassemblyChunk,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::end(
            this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DisassemblyChunk>>::destroy_DisassemblyChunk_0(
                *__Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ede4e(this: *mut Self) {
        Self::__Cr_clear_40a08(this);
        if !__Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
        )
        .is_null()
        {
            allocator_traits::<allocator<DisassemblyChunk>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
                ),
                __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
                ),
                __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::capacity(
                    this as *const __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<InternalPropertyMirror> {
    #[inline]
    pub unsafe fn __Cr_clear_59e23(this: *mut Self) {
        Self::__destruct_at_end_InternalPropertyMirror_ptr(
            this,
            __split_buffer_size_layout_036c::begin(this as *mut __split_buffer_size_layout_036c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_InternalPropertyMirror_ptr(
        this: *mut Self,
        __new_last: *mut InternalPropertyMirror,
    ) {
        Self::__destruct_at_end_InternalPropertyMirror_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_InternalPropertyMirror_ptr_false_type(
        this: *mut Self,
        __new_last: *mut InternalPropertyMirror,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_036c::end(this as *mut __split_buffer_size_layout_036c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<InternalPropertyMirror>>::destroy_InternalPropertyMirror_0(
                *__split_buffer_size_layout_036c::__get_allocator(this as *mut __split_buffer_size_layout_036c),
                end,
            );
        }
        __split_buffer_size_layout_036c::__set_sentinel(this as *mut __split_buffer_size_layout_036c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9a886(this: *mut Self) {
        Self::__Cr_clear_59e23(this);
        if !__split_buffer_size_layout_036c::__front_cap(this as *mut __split_buffer_size_layout_036c).is_null() {
            allocator_traits::<allocator<InternalPropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_036c::__get_allocator(this as *mut __split_buffer_size_layout_036c),
                __split_buffer_size_layout_036c::__front_cap(this as *mut __split_buffer_size_layout_036c),
                __split_buffer_size_layout_036c::capacity(this as *const __split_buffer_size_layout_036c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PrivatePropertyMirror> {
    #[inline]
    pub unsafe fn __Cr_clear_21253(this: *mut Self) {
        Self::__destruct_at_end_PrivatePropertyMirror_ptr(
            this,
            __Cr___split_buffer_size_layout_4213_b4213::begin(this as *mut __Cr___split_buffer_size_layout_4213_b4213),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PrivatePropertyMirror_ptr(this: *mut Self, __new_last: *mut PrivatePropertyMirror) {
        Self::__destruct_at_end_PrivatePropertyMirror_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PrivatePropertyMirror_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PrivatePropertyMirror,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_4213_b4213::end(this as *mut __Cr___split_buffer_size_layout_4213_b4213);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PrivatePropertyMirror>>::destroy_PrivatePropertyMirror_0(
                *__Cr___split_buffer_size_layout_4213_b4213::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_4213_b4213,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_4213_b4213::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_4213_b4213,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8db88(this: *mut Self) {
        Self::__Cr_clear_21253(this);
        if !__Cr___split_buffer_size_layout_4213_b4213::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_4213_b4213,
        )
        .is_null()
        {
            allocator_traits::<allocator<PrivatePropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_4213_b4213::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_4213_b4213,
                ),
                __Cr___split_buffer_size_layout_4213_b4213::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_4213_b4213,
                ),
                __Cr___split_buffer_size_layout_4213_b4213::capacity(
                    this as *const __Cr___split_buffer_size_layout_4213_b4213,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PropertyMirror> {
    #[inline]
    pub unsafe fn __Cr_clear_a4447(this: *mut Self) {
        Self::__destruct_at_end_PropertyMirror_ptr(
            this,
            __split_buffer_size_layout_54b1::begin(this as *mut __split_buffer_size_layout_54b1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PropertyMirror_ptr(this: *mut Self, __new_last: *mut PropertyMirror) {
        Self::__destruct_at_end_PropertyMirror_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PropertyMirror_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PropertyMirror,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_54b1::end(this as *mut __split_buffer_size_layout_54b1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PropertyMirror>>::destroy_PropertyMirror_0(
                *__split_buffer_size_layout_54b1::__get_allocator(this as *mut __split_buffer_size_layout_54b1),
                end,
            );
        }
        __split_buffer_size_layout_54b1::__set_sentinel(this as *mut __split_buffer_size_layout_54b1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f135a(this: *mut Self) {
        Self::__Cr_clear_a4447(this);
        if !__split_buffer_size_layout_54b1::__front_cap(this as *mut __split_buffer_size_layout_54b1).is_null() {
            allocator_traits::<allocator<PropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_54b1::__get_allocator(this as *mut __split_buffer_size_layout_54b1),
                __split_buffer_size_layout_54b1::__front_cap(this as *mut __split_buffer_size_layout_54b1),
                __split_buffer_size_layout_54b1::capacity(this as *const __split_buffer_size_layout_54b1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<String16> {
    #[inline]
    pub unsafe fn __Cr_clear_aa721(this: *mut Self) {
        Self::__destruct_at_end_String16_ptr(
            this,
            __split_buffer_size_layout_4428::begin(this as *mut __split_buffer_size_layout_4428),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_String16_ptr(this: *mut Self, __new_last: *mut String16) {
        Self::__destruct_at_end_String16_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_String16_ptr_false_type(
        this: *mut Self,
        __new_last: *mut String16,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4428::end(this as *mut __split_buffer_size_layout_4428);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<String16>>::destroy_String16_ptr(
                *__split_buffer_size_layout_4428::__get_allocator(this as *mut __split_buffer_size_layout_4428),
                end,
            );
        }
        __split_buffer_size_layout_4428::__set_sentinel(this as *mut __split_buffer_size_layout_4428, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7ea6f(this: *mut Self) {
        Self::__Cr_clear_aa721(this);
        if !__split_buffer_size_layout_4428::__front_cap(this as *mut __split_buffer_size_layout_4428).is_null() {
            allocator_traits::<allocator<String16>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4428::__get_allocator(this as *mut __split_buffer_size_layout_4428),
                __split_buffer_size_layout_4428::__front_cap(this as *mut __split_buffer_size_layout_4428),
                __split_buffer_size_layout_4428::capacity(this as *const __split_buffer_size_layout_4428),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor> {
    #[inline]
    pub unsafe fn __Cr_clear_feaed(this: *mut Self) {
        Self::__destruct_at_end_ProfileDescriptor_ptr(
            this,
            __split_buffer_size_layout_20a4::begin(this as *mut __split_buffer_size_layout_20a4),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ProfileDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) {
        Self::__destruct_at_end_ProfileDescriptor_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ProfileDescriptor_ptr_false_type(
        this: *mut Self,
        __new_last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_20a4::end(this as *mut __split_buffer_size_layout_20a4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::destroy_ProfileDescriptor_0(
                *__split_buffer_size_layout_20a4::__get_allocator(this as *mut __split_buffer_size_layout_20a4),
                end,
            );
        }
        __split_buffer_size_layout_20a4::__set_sentinel(this as *mut __split_buffer_size_layout_20a4, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a9ac9(this: *mut Self) {
        Self::__Cr_clear_feaed(this);
        if !__split_buffer_size_layout_20a4::__front_cap(this as *mut __split_buffer_size_layout_20a4).is_null() {
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_20a4::__get_allocator(this as *mut __split_buffer_size_layout_20a4),
                __split_buffer_size_layout_20a4::__front_cap(this as *mut __split_buffer_size_layout_20a4),
                __split_buffer_size_layout_20a4::capacity(this as *const __split_buffer_size_layout_20a4),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_State_ptr_3c27__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_State_ptr_3c27__ConstructTransaction) {
        __split_buffer_State_ptr_3c27__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_u16_2842__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_u16_2842__ConstructTransaction) {
        __split_buffer_u16_2842__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_ObjectStatsEntry_210a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ObjectStatsEntry_210a__ConstructTransaction) {
        __split_buffer_ObjectStatsEntry_210a__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_BasePage_ptr_29e2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BasePage_ptr_29e2__ConstructTransaction) {
        __split_buffer_BasePage_ptr_29e2__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_i32_ptr_8d4e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i32_ptr_8d4e__ConstructTransaction) {
        __split_buffer_i32_ptr_8d4e__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_i32_ptr_1938__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i32_ptr_1938__ConstructTransaction) {
        __split_buffer_i32_ptr_1938__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_i32_263d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i32_263d__ConstructTransaction) {
        __split_buffer_i32_263d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_JsType_b5a1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JsType_b5a1__ConstructTransaction) {
        __split_buffer_JsType_b5a1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer___state_i8_ptr_c319__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer___state_i8_ptr_c319__ConstructTransaction) {
        __split_buffer___state_i8_ptr_c319__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_csub_match_1106__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_csub_match_1106__ConstructTransaction) {
        __split_buffer_csub_match_1106__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_fc4a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fc4a__ConstructTransaction) {
        __split_buffer_fc4a__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_46fe__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_46fe__ConstructTransaction) {
        __split_buffer_46fe__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_e5a7__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e5a7__ConstructTransaction) {
        __split_buffer_e5a7__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_e2b7__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e2b7__ConstructTransaction) {
        __split_buffer_e2b7__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_3058__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3058__ConstructTransaction) {
        __split_buffer_3058__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_4b9f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4b9f__ConstructTransaction) {
        __split_buffer_4b9f__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_4b14__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4b14__ConstructTransaction) {
        __split_buffer_4b14__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_6c13__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6c13__ConstructTransaction) {
        __split_buffer_6c13__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_9d88__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9d88__ConstructTransaction) {
        __split_buffer_9d88__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_e6cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e6cb__ConstructTransaction) {
        __split_buffer_e6cb__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_ssub_match_35cc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ssub_match_35cc__ConstructTransaction) {
        __split_buffer_ssub_match_35cc__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_100a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_100a__ConstructTransaction) {
        __split_buffer_100a__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_6380__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6380__ConstructTransaction) {
        __split_buffer_6380__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction) {
        __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_1a8e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1a8e__ConstructTransaction) {
        __split_buffer_1a8e__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_d258__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d258__ConstructTransaction) {
        __split_buffer_d258__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_cff2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cff2__ConstructTransaction) {
        __split_buffer_cff2__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_e572__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e572__ConstructTransaction) {
        __split_buffer_e572__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_b6f7__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b6f7__ConstructTransaction) {
        __split_buffer_b6f7__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_a9cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_a9cb__ConstructTransaction) {
        __split_buffer_a9cb__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_d53f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d53f__ConstructTransaction) {
        __split_buffer_d53f__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_u32_a8d9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_u32_a8d9__ConstructTransaction) {
        __split_buffer_u32_a8d9__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_usize_ptr_67df__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_usize_ptr_67df__ConstructTransaction) {
        __split_buffer_usize_ptr_67df__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_b42b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_b42b__ConstructTransaction) {
        __split_buffer_Node_ptr_b42b__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_AddressRegion_461d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AddressRegion_461d__ConstructTransaction) {
        __split_buffer_AddressRegion_461d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_JSDispatchHandle_885b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JSDispatchHandle_885b__ConstructTransaction) {
        __split_buffer_JSDispatchHandle_885b__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_UniqueArray_i8_63a7__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_UniqueArray_i8_63a7__ConstructTransaction) {
        __split_buffer_UniqueArray_i8_63a7__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_CoverageBlock_2cad__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_CoverageBlock_2cad__ConstructTransaction) {
        __split_buffer_CoverageBlock_2cad__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_SampleInfo_ptr_bb7d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SampleInfo_ptr_bb7d__ConstructTransaction) {
        __split_buffer_SampleInfo_ptr_bb7d__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_8363__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8363__ConstructTransaction) {
        __split_buffer_8363__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_4cee__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4cee__ConstructTransaction) {
        __split_buffer_4cee__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_2638__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2638__ConstructTransaction) {
        __split_buffer_2638__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_c7a8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c7a8__ConstructTransaction) {
        __split_buffer_c7a8__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_bb01__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_bb01__ConstructTransaction) {
        __split_buffer_Node_ptr_bb01__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_9c99__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9c99__ConstructTransaction) {
        __split_buffer_9c99__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_Handle_Object_ae8b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Handle_Object_ae8b__ConstructTransaction) {
        __split_buffer_Handle_Object_ae8b__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_7559__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7559__ConstructTransaction) {
        __split_buffer_7559__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_HeapEntry_ptr_dcd5__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_HeapEntry_ptr_dcd5__ConstructTransaction) {
        __split_buffer_HeapEntry_ptr_dcd5__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_49cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_49cb__ConstructTransaction) {
        __split_buffer_49cb__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_3618__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3618__ConstructTransaction) {
        __split_buffer_3618__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_118e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_118e__ConstructTransaction) {
        __split_buffer_118e__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_1b45__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1b45__ConstructTransaction) {
        __split_buffer_1b45__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_PooledPage_0b7f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_PooledPage_0b7f__ConstructTransaction) {
        __split_buffer_PooledPage_0b7f__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_219a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_219a__ConstructTransaction) {
        __split_buffer_219a__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_0ffc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_0ffc__ConstructTransaction) {
        __split_buffer_0ffc__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_c23f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c23f__ConstructTransaction) {
        __split_buffer_c23f__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_27a8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_27a8__ConstructTransaction) {
        __split_buffer_27a8__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_iterator_44e1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_iterator_44e1__ConstructTransaction) {
        __split_buffer_iterator_44e1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_0893__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_0893__ConstructTransaction) {
        __split_buffer_0893__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_47f9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_47f9__ConstructTransaction) {
        __split_buffer_47f9__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_3d08__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3d08__ConstructTransaction) {
        __split_buffer_3d08__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_e853__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e853__ConstructTransaction) {
        __split_buffer_e853__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_e74c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e74c__ConstructTransaction) {
        __split_buffer_e74c__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_64ef__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_64ef__ConstructTransaction) {
        __split_buffer_64ef__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_60c3__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_60c3__ConstructTransaction) {
        __split_buffer_60c3__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_NodeState_ptr_5ec3__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_NodeState_ptr_5ec3__ConstructTransaction) {
        __split_buffer_NodeState_ptr_5ec3__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_NodeState_ptr_145e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_NodeState_ptr_145e__ConstructTransaction) {
        __split_buffer_NodeState_ptr_145e__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_ptr_ac34__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_ptr_ac34__ConstructTransaction) {
        __split_buffer_Node_ptr_ptr_ac34__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_ptr_0258__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_ptr_0258__ConstructTransaction) {
        __split_buffer_Node_ptr_ptr_0258__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_NodeState_ptr_ddc8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_NodeState_ptr_ddc8__ConstructTransaction) {
        __split_buffer_NodeState_ptr_ddc8__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_RpoNumber_ptr_736d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_RpoNumber_ptr_736d__ConstructTransaction) {
        __split_buffer_RpoNumber_ptr_736d__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_OpIndex_ptr_6958__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_OpIndex_ptr_6958__ConstructTransaction) {
        __split_buffer_OpIndex_ptr_6958__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_b84f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_b84f__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_b84f__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_a8cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_a8cb__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_a8cb__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_0346__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_0346__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_0346__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_2f62__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_2f62__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_2f62__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_f82f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_f82f__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_f82f__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_63be__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_63be__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_63be__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_5413__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_5413__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_5413__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_b219__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_b219__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_b219__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_0cc3__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_0cc3__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_0cc3__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_601f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_601f__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_601f__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_4044__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_4044__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_4044__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_203a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_203a__ConstructTransaction) {
        __split_buffer_203a__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_96f6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_96f6__ConstructTransaction) {
        __split_buffer_96f6__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_fdea__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fdea__ConstructTransaction) {
        __split_buffer_fdea__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_e577__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e577__ConstructTransaction) {
        __split_buffer_e577__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_977a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_977a__ConstructTransaction) {
        __split_buffer_977a__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_cb75__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cb75__ConstructTransaction) {
        __split_buffer_cb75__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_bb1b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_bb1b__ConstructTransaction) {
        __split_buffer_bb1b__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_db35__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_db35__ConstructTransaction) {
        __split_buffer_db35__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_7f05__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7f05__ConstructTransaction) {
        __split_buffer_7f05__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_5e05__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_5e05__ConstructTransaction) {
        __split_buffer_5e05__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_6139__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6139__ConstructTransaction) {
        __split_buffer_6139__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_26db__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_26db__ConstructTransaction) {
        __split_buffer_26db__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_f7d2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f7d2__ConstructTransaction) {
        __split_buffer_f7d2__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_52f6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_52f6__ConstructTransaction) {
        __split_buffer_52f6__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_NameMap_f284__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_NameMap_f284__ConstructTransaction) {
        __split_buffer_NameMap_f284__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_04c9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_04c9__ConstructTransaction) {
        __split_buffer_04c9__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_f9c1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f9c1__ConstructTransaction) {
        __split_buffer_f9c1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Value_69ee__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Value_69ee__ConstructTransaction) {
        __split_buffer_Value_69ee__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_f156__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f156__ConstructTransaction) {
        __split_buffer_f156__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_TypeDefinition_cd49__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeDefinition_cd49__ConstructTransaction) {
        __split_buffer_TypeDefinition_cd49__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_f2d4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f2d4__ConstructTransaction) {
        __split_buffer_f2d4__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_ValueType_8885__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ValueType_8885__ConstructTransaction) {
        __split_buffer_ValueType_8885__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_WasmCode_ptr_3a7c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmCode_ptr_3a7c__ConstructTransaction) {
        __split_buffer_WasmCode_ptr_3a7c__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_cbba__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cbba__ConstructTransaction) {
        __split_buffer_cbba__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_WasmFunction_e879__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmFunction_e879__ConstructTransaction) {
        __split_buffer_WasmFunction_e879__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_WasmMemory_09d6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmMemory_09d6__ConstructTransaction) {
        __split_buffer_WasmMemory_09d6__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_WireBytesRef_dde2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WireBytesRef_dde2__ConstructTransaction) {
        __split_buffer_WireBytesRef_dde2__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_State_ptr_be46__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_State_ptr_be46__ConstructTransaction) {
        __split_buffer_State_ptr_be46__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_DisassemblyChunk_2e23__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_DisassemblyChunk_2e23__ConstructTransaction) {
        __split_buffer_DisassemblyChunk_2e23__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_CachedScript_ptr_eda2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_CachedScript_ptr_eda2__ConstructTransaction) {
        __split_buffer_CachedScript_ptr_eda2__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_void_ptr_74c1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_void_ptr_74c1__ConstructTransaction) {
        __split_buffer_void_ptr_74c1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __Cr___split_buffer_03b59<i32> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_a2b9e(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_i32_263d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_409a::end(this as *mut __split_buffer_size_layout_409a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<i32>>::construct_i32_ptr::<allocator<i32>>(
                *__split_buffer_size_layout_409a::__get_allocator(this as *mut __split_buffer_size_layout_409a),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_3058 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_af841(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_3058__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_795c::end(this as *mut __split_buffer_size_layout_795c),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_pair_usize_const_i8_ptr>::construct_pair_usize_const_i8_ptr_0(
                *__split_buffer_size_layout_795c::__get_allocator(this as *mut __split_buffer_size_layout_795c),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_6c13 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_cc52b(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_6c13__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_f7dc::end(this as *mut __split_buffer_size_layout_f7dc),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_pair_VariableProxy_ptr_i32>::construct_pair_VariableProxy_ptr_i32_0(
                *__split_buffer_size_layout_f7dc::__get_allocator(this as *mut __split_buffer_size_layout_f7dc),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_ssub_match_35cc {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_0c8d0(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_ssub_match_35cc__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_8244::end(this as *mut __split_buffer_size_layout_8244),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_ssub_match>::construct_ssub_match_0(
                *__split_buffer_size_layout_8244::__get_allocator(this as *mut __split_buffer_size_layout_8244),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_59025(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<u32> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_6186f(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_u32_a8d9__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_fbce::end(this as *mut __split_buffer_size_layout_fbce),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u32>>::__Cr_construct_T_T_361_d5989(
                *__split_buffer_size_layout_fbce::__get_allocator(this as *mut __split_buffer_size_layout_fbce),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<u16> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ab269(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_u16_2842__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_2a19::end(this as *mut __split_buffer_size_layout_2a19),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_361(
                *__split_buffer_size_layout_2a19::__get_allocator(this as *mut __split_buffer_size_layout_2a19),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_i8_ptr(this: *mut Self, mut __first: *mut i8, __n: usize) {
        let mut tx = __split_buffer_u16_2842__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_2a19::end(this as *mut __split_buffer_size_layout_2a19),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_i8_ref_361(
                *__split_buffer_size_layout_2a19::__get_allocator(this as *mut __split_buffer_size_layout_2a19),
                tx.__pos_,
                *__first,
            );
            tx.__pos_ = tx.__pos_.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_const_i8_ptr_i8_ptr_usize_796_1634a(
        this: *mut Self,
        mut __first: *const i8,
        __n: usize,
    ) {
        let mut tx = __split_buffer_u16_2842__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_2a19::end(this as *mut __split_buffer_size_layout_2a19),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_i8_ref_361(
                *__split_buffer_size_layout_2a19::__get_allocator(this as *mut __split_buffer_size_layout_2a19),
                tx.__pos_,
                *__first,
            );
            tx.__pos_ = tx.__pos_.add(1);
            __first = __first.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<CoverageBlock> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_eadb8(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_CoverageBlock_2cad__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_794f::end(this as *mut __split_buffer_size_layout_794f),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_0(
                *__split_buffer_size_layout_794f::__get_allocator(this as *mut __split_buffer_size_layout_794f),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<Handle<crate::src::objects::objects::Object>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_80ad2(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_Handle_Object_ae8b__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_9159::end(this as *mut __split_buffer_size_layout_9159),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Handle_Object::construct_Handle_Object_0(
                *__split_buffer_size_layout_9159::__get_allocator(this as *mut __split_buffer_size_layout_9159),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<LocalUnchecked<Value>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_85a2b(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_118e__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_a1db::end(this as *mut __split_buffer_size_layout_a1db),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_LocalUnchecked_Value::__Cr_construct_T_T_361_a7c09(
                *__split_buffer_size_layout_a1db::__get_allocator(this as *mut __split_buffer_size_layout_a1db),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_c23f {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ee57e(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_c23f__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_bc26::end(this as *mut __split_buffer_size_layout_bc26),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_TaggedImpl_1_usize>::construct_TaggedImpl_1_usize_0(
                *__split_buffer_size_layout_bc26::__get_allocator(this as *mut __split_buffer_size_layout_bc26),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<DebugSideTable_Entry_Value> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_294ba(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_Value_69ee__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_28b0::end(this as *mut __split_buffer_size_layout_28b0),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DebugSideTable_Entry_Value>>::construct_Value_0(
                *__split_buffer_size_layout_28b0::__get_allocator(this as *mut __split_buffer_size_layout_28b0),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<TypeDefinition> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_e0d49(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_TypeDefinition_cd49__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_68b8::end(this as *mut __split_buffer_size_layout_68b8),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<TypeDefinition>>::construct_TypeDefinition_0(
                *__split_buffer_size_layout_68b8::__get_allocator(this as *mut __split_buffer_size_layout_68b8),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<ValueType> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_920d8(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_ValueType_8885__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_2eb9::end(this as *mut __split_buffer_size_layout_2eb9),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<ValueType>>::construct_ValueType_0(
                *__split_buffer_size_layout_2eb9::__get_allocator(this as *mut __split_buffer_size_layout_2eb9),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<WasmFunction> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ae20d(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_WasmFunction_e879__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_e44f::end(this as *mut __split_buffer_size_layout_e44f),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<WasmFunction>>::construct_WasmFunction_0(
                *__split_buffer_size_layout_e44f::__get_allocator(this as *mut __split_buffer_size_layout_e44f),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<WasmMemory> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_8e7f2(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_WasmMemory_09d6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_f65f::end(this as *mut __split_buffer_size_layout_f65f),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<WasmMemory>>::construct_WasmMemory_0(
                *__split_buffer_size_layout_f65f::__get_allocator(this as *mut __split_buffer_size_layout_f65f),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<WireBytesRef> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_72d60(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_WireBytesRef_dde2__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_8dd8::end(this as *mut __split_buffer_size_layout_8dd8),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<WireBytesRef>>::construct_WireBytesRef_0(
                *__split_buffer_size_layout_8dd8::__get_allocator(this as *mut __split_buffer_size_layout_8dd8),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<sub_match<*const i8>> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_csub_match_ref(this: *mut Self, __n: usize, __x: *const sub_match<*const i8>) {
        let mut tx = __split_buffer_csub_match_1106__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_3279::end(this as *mut __split_buffer_size_layout_3279),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_csub_match::__Cr_construct_T_T_T_361_6f243::<
                allocator<sub_match<*const i8>>,
                sub_match<*const i8>,
            >(
                *__split_buffer_size_layout_3279::__get_allocator(this as *mut __split_buffer_size_layout_3279),
                tx.__pos_,
                __x,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_e0f6(
        this: *mut Self,
        mut __first: __wrap_iter<*mut variant_HistogramUpdate_4b84>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_a9cb__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_0bd5::end(this as *mut __split_buffer_size_layout_0bd5),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<variant_HistogramUpdate_4b84>>::__Cr_construct_T_T_T_361_5c3b5::<
                allocator<variant_HistogramUpdate_4b84>,
                variant_HistogramUpdate_4b84,
            >(
                *__split_buffer_size_layout_0bd5::__get_allocator(this as *mut __split_buffer_size_layout_0bd5),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut variant_HistogramUpdate_4b84>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

impl __Cr___split_buffer_03b59<u8> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_const_i8_ptr_i8_ptr_usize_796_12c58(
        this: *mut Self,
        mut __first: *const i8,
        __n: usize,
    ) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(
                *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                tx.__pos_,
                *__first,
            );
            tx.__pos_ = tx.__pos_.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(
                *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(
                *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_u16_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const u16>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u8>>::construct_u8_u16_ref_0(
                *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }
}

impl __Cr___split_buffer_70ae5<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: StrongRootAllocator_usize,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>) =
            __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e402(
                __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d1180(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
        )
        .is_null()
        {
            allocator_traits::<StrongRootAllocator_usize>::deallocate_StrongRootAllocator_usize_ref(
                __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
                ),
                __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
                ),
                __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::capacity(
                    this as *const __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32> {
    #[inline]
    pub unsafe fn new___split_buffer_4b14_ref(__c: *mut Self) -> Self {
        let this = Self { base: (*__c).base };
        __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::__reset(
            __c as *mut __Cr___split_buffer_pointer_layout_dd893<*mut pair_Tagged_String__i32>,
        );
        this
    }
}
