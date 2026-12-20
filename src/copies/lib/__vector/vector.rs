//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue, ValueParserHandler_ContainerState};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorSession_Inspectable, V8StackTraceId};
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::LocalUnchecked;
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_profiler::{CpuProfileDeoptInfo, HeapStatsUpdate};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__algorithm::copy_n::{
    __Cr___copy_n_T_isize_T_35_0f65d, __Cr___copy_n_T_isize_T_35_9bd7d, __Cr___copy_n_T_isize_T_35_9d6fd,
    __Cr___copy_n_T_isize_T_35_a3d21,
};
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__algorithm::move_::__Cr_move__T_T_T_118_e2d17;
use crate::lib::__algorithm::move_backward::__Cr_move_backward_T_T_T_128_1c0af;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_268cb, __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d,
    __Cr_distance_T_T_73_ddf07, __Cr_distance_T_T_73_f178b,
};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::next::{
    __Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_92ef5, __Cr_next_T_isize_28_989f9, __Cr_next_T_isize_28_aeee3,
    __Cr_next_T_isize_28_ca4eb,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
    __wrap_iter_0ecf, __wrap_iter_const_string_view_ptr, __wrap_iter_eba5, op_eq_194,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_1ee2, allocator_772a, allocator_Local, allocator_SmallVector_OpIndex_2,
    allocator_TaggedImpl_1_usize, allocator_pair_VariableProxy_ptr_i32, allocator_pair_i32_String16,
    allocator_pair_usize_const_i8_ptr, allocator_pair_usize_usize, allocator_ssub_match, allocator_string_view,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_4793, allocator_traits_allocator_Handle_BytecodeArray,
    allocator_traits_allocator_Handle_Object, allocator_traits_allocator_NameMap,
    allocator_traits_allocator_UniqueArray_i8, allocator_traits_allocator_shared_ptr_StackFrame,
    allocator_traits_allocator_string, allocator_traits_allocator_weak_ptr_NativeModule,
};
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056,
    __Cr_unique_ptr_Task_abff1, unique_ptr_AssumptionsJournal, unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace,
    unique_ptr_BlockVector, unique_ptr_BreakLocation, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_CoverageRange, unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase,
    unique_ptr_DebugSymbols, unique_ptr_DictionaryValue, unique_ptr_EntryPreview, unique_ptr_Evacuator,
    unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot, unique_ptr_InternalPropertyDescriptor, unique_ptr_Location,
    unique_ptr_LocationRange, unique_ptr_LogCodesTask, unique_ptr_Node, unique_ptr_ParallelItem,
    unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_RememberedSetUpdatingItem,
    unique_ptr_ResolvedBreakpoint, unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample,
    unique_ptr_Scavenger, unique_ptr_Scope, unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition,
    unique_ptr_StackMemory, unique_ptr_TaskState, unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob,
    unique_ptr_UnoptimizedCompilationJob, unique_ptr_UpdatingItem, unique_ptr_V8DebuggerScript, unique_ptr_Value,
    unique_ptr_WasmCode, unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_70ae5, __Cr___split_buffer_size_layout_1fc79,
    __Cr___split_buffer_size_layout_4213_b4213, __Cr___split_buffer_size_layout_bd5b_0bd5b,
    __Cr___split_buffer_size_layout_e771_0e771, __Cr___split_buffer_size_layout_e9f3f, __split_buffer_3058,
    __split_buffer_42a7, __split_buffer_4cba, __split_buffer_6c13, __split_buffer_Local_fcd1, __split_buffer_abb0,
    __split_buffer_c23f, __split_buffer_pair_usize_usize_1f82, __split_buffer_size_layout_015d,
    __split_buffer_size_layout_036c, __split_buffer_size_layout_04bf, __split_buffer_size_layout_04cf,
    __split_buffer_size_layout_0763, __split_buffer_size_layout_0989, __split_buffer_size_layout_0e92,
    __split_buffer_size_layout_119c, __split_buffer_size_layout_125b, __split_buffer_size_layout_1c9b,
    __split_buffer_size_layout_20a4, __split_buffer_size_layout_24d9, __split_buffer_size_layout_289c,
    __split_buffer_size_layout_2954, __split_buffer_size_layout_2bdd, __split_buffer_size_layout_2cb1,
    __split_buffer_size_layout_2e5a, __split_buffer_size_layout_33ce, __split_buffer_size_layout_3769,
    __split_buffer_size_layout_3820, __split_buffer_size_layout_3a54, __split_buffer_size_layout_3d75,
    __split_buffer_size_layout_3d76, __split_buffer_size_layout_3df8, __split_buffer_size_layout_3e0c,
    __split_buffer_size_layout_3e7f, __split_buffer_size_layout_3f28, __split_buffer_size_layout_409a,
    __split_buffer_size_layout_4203, __split_buffer_size_layout_4428, __split_buffer_size_layout_44d4,
    __split_buffer_size_layout_463d, __split_buffer_size_layout_4648, __split_buffer_size_layout_4751,
    __split_buffer_size_layout_4952, __split_buffer_size_layout_4c94, __split_buffer_size_layout_4d16,
    __split_buffer_size_layout_4fec, __split_buffer_size_layout_5241, __split_buffer_size_layout_53b2,
    __split_buffer_size_layout_54b1, __split_buffer_size_layout_5824, __split_buffer_size_layout_5b47,
    __split_buffer_size_layout_5ee9, __split_buffer_size_layout_75ed, __split_buffer_size_layout_7626,
    __split_buffer_size_layout_794f, __split_buffer_size_layout_7df4, __split_buffer_size_layout_7f32,
    __split_buffer_size_layout_809e, __split_buffer_size_layout_8191, __split_buffer_size_layout_8212,
    __split_buffer_size_layout_8547, __split_buffer_size_layout_89f2, __split_buffer_size_layout_8d36,
    __split_buffer_size_layout_9778, __split_buffer_size_layout_991f, __split_buffer_size_layout_99f0,
    __split_buffer_size_layout_9c90, __split_buffer_size_layout_a075, __split_buffer_size_layout_a64d,
    __split_buffer_size_layout_a6a0, __split_buffer_size_layout_a7ff, __split_buffer_size_layout_a902,
    __split_buffer_size_layout_a9b6, __split_buffer_size_layout_acc6, __split_buffer_size_layout_ad6c,
    __split_buffer_size_layout_ae24, __split_buffer_size_layout_afac, __split_buffer_size_layout_b226,
    __split_buffer_size_layout_b7f9, __split_buffer_size_layout_bfaa, __split_buffer_size_layout_c755,
    __split_buffer_size_layout_c979, __split_buffer_size_layout_cd2b, __split_buffer_size_layout_d167,
    __split_buffer_size_layout_d526, __split_buffer_size_layout_dbde, __split_buffer_size_layout_ddd7,
    __split_buffer_size_layout_de2e, __split_buffer_size_layout_df0a, __split_buffer_size_layout_e3e8,
    __split_buffer_size_layout_e476, __split_buffer_size_layout_e656, __split_buffer_size_layout_f651,
    __split_buffer_size_layout_f6fb, __split_buffer_size_layout_fe78, __split_buffer_ssub_match_35cc,
    __split_buffer_string_view_d355, __split_buffer_usize_3b9e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__Cr___tree_node_51565, __tree_const_iterator_Segment_007c, __tree_const_iterator_i32_50d3};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::is_pointer_in_range::__is_pointer_in_range;
use crate::lib::__utility::pair::{
    pair, pair_9527, pair_Global_Context_const_i8_ptr, pair_const_string_const_string,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
    pair_u32_CallTargetVector,
};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Chunk_allocator_Chunk_71fcd, __Cr___vector_layout_Entry_allocator_Entry_94db6,
    __Cr___vector_layout_Segment_allocator_Segment_8534a, __Cr___vector_layout_Value_allocator_Value_a21db,
    __Cr___vector_layout_a0653, __vector_layout_0051, __vector_layout_0198, __vector_layout_034c, __vector_layout_0592,
    __vector_layout_072c, __vector_layout_0b6c, __vector_layout_0bdc, __vector_layout_0e0f, __vector_layout_102d,
    __vector_layout_10aa, __vector_layout_14b8, __vector_layout_15cb, __vector_layout_178c, __vector_layout_1ce9,
    __vector_layout_1f9d, __vector_layout_21a0, __vector_layout_21dc, __vector_layout_2b9a, __vector_layout_308a,
    __vector_layout_3608, __vector_layout_391c, __vector_layout_3c0c, __vector_layout_4060, __vector_layout_4244,
    __vector_layout_4664, __vector_layout_4832, __vector_layout_4b24, __vector_layout_5184, __vector_layout_5424,
    __vector_layout_5718, __vector_layout_57db, __vector_layout_5d24, __vector_layout_5de4, __vector_layout_628c,
    __vector_layout_68b4, __vector_layout_68ef, __vector_layout_6b70, __vector_layout_6d66, __vector_layout_6dcf,
    __vector_layout_6ef3, __vector_layout_6f61, __vector_layout_7742, __vector_layout_7752, __vector_layout_8254,
    __vector_layout_83ee, __vector_layout_855b, __vector_layout_8573, __vector_layout_880d, __vector_layout_884b,
    __vector_layout_8ac0, __vector_layout_8b18, __vector_layout_8b47, __vector_layout_8d21, __vector_layout_90be,
    __vector_layout_91cb, __vector_layout_92cf, __vector_layout_9458, __vector_layout_9820, __vector_layout_9db3,
    __vector_layout_9eeb, __vector_layout_AddressRegion_f771, __vector_layout_BigO_allocator_BigO,
    __vector_layout_BigUnit_allocator_BigUnit, __vector_layout_BreakLocation_c8ca, __vector_layout_CallbackData_2651,
    __vector_layout_CallbackData_8fed, __vector_layout_CodeCommentEntry_ca72, __vector_layout_ContainerState_7c89,
    __vector_layout_CoverageBlock_ddf2, __vector_layout_CoverageFunction_b168, __vector_layout_CoverageScript_bc35,
    __vector_layout_DelayedEntry_d287, __vector_layout_DisassemblyChunk_562c, __vector_layout_EntryBuilder_891b,
    __vector_layout_EntryInfo_allocator_EntryInfo, __vector_layout_EntryMirror_bd7b,
    __vector_layout_EnvelopeEncoder_8400, __vector_layout_ExportData_allocator_ExportData,
    __vector_layout_Handle_Object_091b, __vector_layout_HeapStatsUpdate_86bd, __vector_layout_ICInfo_allocator_ICInfo,
    __vector_layout_JsType_allocator_JsType, __vector_layout_Line_allocator_Line,
    __vector_layout_Local_allocator_Local, __vector_layout_Locale_allocator_Locale, __vector_layout_LoopUsedNodes_b945,
    __vector_layout_MarkingItem_bf17, __vector_layout_MeasureUnit_399a, __vector_layout_NameMap_allocator_NameMap,
    __vector_layout_PageStatistics_4102, __vector_layout_Part_allocator_Part, __vector_layout_PatternData_a42f,
    __vector_layout_PatternItem_e832, __vector_layout_PatternMap_allocator_PatternMap,
    __vector_layout_PooledPage_allocator_PooledPage, __vector_layout_PropertyMirror_6d54,
    __vector_layout_SpaceStatistics_cb4d, __vector_layout_SpillSlotInfo_b428, __vector_layout_Stream_allocator_Stream,
    __vector_layout_String16_allocator_String16, __vector_layout_SweepingState_6bb8,
    __vector_layout_SweptPageState_5d72, __vector_layout_TimeInterval_b44d, __vector_layout_TypeDefinition_c199,
    __vector_layout_UnicodeString_02e3, __vector_layout_UniqueArray_i8_783f, __vector_layout_V8StackTraceId_c064,
    __vector_layout_ValueType_allocator_ValueType, __vector_layout_VirtualMemory_62da,
    __vector_layout_WasmCode_ptr_aa85, __vector_layout_WasmDataSegment_3388, __vector_layout_WasmFunction_c549,
    __vector_layout_WasmMemory_allocator_WasmMemory, __vector_layout_WasmTable_allocator_WasmTable,
    __vector_layout_WeakScriptHandle_006c, __vector_layout_WireBytesRef_fe5a,
    __vector_layout___state_i8_allocator___state_i8, __vector_layout_a1e8, __vector_layout_a394, __vector_layout_a4d0,
    __vector_layout_a5d9, __vector_layout_a831, __vector_layout_ab1f, __vector_layout_ad87, __vector_layout_afb2,
    __vector_layout_b074, __vector_layout_b2e8, __vector_layout_b31f, __vector_layout_b73d, __vector_layout_b7fc,
    __vector_layout_b829, __vector_layout_baca, __vector_layout_bb1f, __vector_layout_bd08, __vector_layout_be8e,
    __vector_layout_c352, __vector_layout_c4ec, __vector_layout_c757, __vector_layout_cc9d, __vector_layout_cdc7,
    __vector_layout_csub_match_allocator_csub_match, __vector_layout_d105, __vector_layout_d34d, __vector_layout_d445,
    __vector_layout_d93b, __vector_layout_d986, __vector_layout_dc12, __vector_layout_e031, __vector_layout_e0e9,
    __vector_layout_e24e, __vector_layout_e55f, __vector_layout_ea59, __vector_layout_ec5d, __vector_layout_edca,
    __vector_layout_ee36, __vector_layout_efbe, __vector_layout_f121, __vector_layout_f8e9, __vector_layout_f9b4,
    __vector_layout_fc34, __vector_layout_fe6c, __vector_layout_ff46, __vector_layout_i32_allocator_i32,
    __vector_layout_i8_allocator_i8, __vector_layout_isize_allocator_isize, __vector_layout_pair_usize_usize_8f97,
    __vector_layout_ssub_match_allocator_ssub_match, __vector_layout_string_allocator_string,
    __vector_layout_string_view_eb05, __vector_layout_thread_allocator_thread, __vector_layout_u16_allocator_u16,
    __vector_layout_unique_ptr_Node_6575, __vector_layout_unique_ptr_Scope_e60c, __vector_layout_unique_ptr_Task_c3c6,
    __vector_layout_unique_ptr_Value_85ba, __vector_layout_vector_Part_a95a, __vector_layout_vector_ValueType_5738,
    __vector_layout_vector_u8_allocator_vector_u8,
};
use crate::lib::__vector::vector::{
    DeferredFinalizationJobDataList, DeferredFinalizationJobDataList___destroy_vector,
    FinalizeUnoptimizedCompilationDataList, PinnedObjects, PinnedObjects__ConstructTransaction, ProfileStackTrace,
    ProfileStackTrace__ConstructTransaction, SpaceStates, SpaceStates__ConstructTransaction,
    SpaceStates___destroy_vector, __Cr_vector_Allocation_53012, __Cr_vector_BasicBlock_ptr_65289,
    __Cr_vector_BasicBlock_ptr_8c753, __Cr_vector_BreakLocation_10815, __Cr_vector_BreakLocation_dc3ae,
    __Cr_vector_CallbackData_193c2, __Cr_vector_CallbackData_bed9e, __Cr_vector_Chunk___destroy_vector_0045f,
    __Cr_vector_Chunk_c13ac, __Cr_vector_Edge_bf4dd, __Cr_vector_Entry_37bb5, __Cr_vector_Entry_489b9,
    __Cr_vector_Entry_7506d, __Cr_vector_Entry__ConstructTransaction_4e8a8,
    __Cr_vector_Entry__ConstructTransaction_7ecad, __Cr_vector_Entry___destroy_vector_05907, __Cr_vector_Entry_ee66f,
    __Cr_vector_Isolate_ptr_e5309, __Cr_vector_Node_ptr_6063a, __Cr_vector_Node_ptr__ConstructTransaction_2f7b8,
    __Cr_vector_Node_ptr__ConstructTransaction_d402d, __Cr_vector_NormalPage_ptr_f8e8a, __Cr_vector_Scope_ptr_7c8f0,
    __Cr_vector_Segment_1f246, __Cr_vector_Segment_33801, __Cr_vector_Segment_ad8aa, __Cr_vector_Segment_b0ef8,
    __Cr_vector_Segment_cdbb0, __Cr_vector_Value__ConstructTransaction_2e38d, __Cr_vector_Value_ee7f6,
    __Cr_vector_Variable_ptr_71979, __Cr_vector_e8887, __Cr_vector_shared_ptr_BackingStore_3182a,
    __Cr_vector_shared_ptr_BackingStore_ac584, __Cr_vector_unique_ptr_CallFrame_38dbf,
    __Cr_vector_unique_ptr_CallFrame___destroy_vector_61fed, __Cr_vector_unique_ptr_CallFrame___destroy_vector_92983,
    __Cr_vector_unique_ptr_CallFrame_bff3d, __Cr_vector_unique_ptr_Domain_6497c,
    __Cr_vector_unique_ptr_Domain___destroy_vector_15dd2, __Cr_vector_unique_ptr_Domain___destroy_vector_66e7a,
    __Cr_vector_unique_ptr_Domain_d7375, __Cr_vector_unique_ptr_SearchMatch_93a89,
    __Cr_vector_unique_ptr_SearchMatch___destroy_vector_33a18,
    __Cr_vector_unique_ptr_SearchMatch___destroy_vector_7f00f, __Cr_vector_unique_ptr_SearchMatch_c7530, vector_0004,
    vector_0004___destroy_vector, vector_002f, vector_002f___destroy_vector, vector_035c, vector_06e0,
    vector_0769__ConstructTransaction, vector_1435__ConstructTransaction, vector_1b58__ConstructTransaction,
    vector_1de1, vector_2f5f, vector_3722, vector_3722___destroy_vector, vector_3a74, vector_3a74___destroy_vector,
    vector_3d19, vector_3d19__ConstructTransaction, vector_3d19___destroy_vector, vector_4606, vector_4946,
    vector_61ba, vector_6a07, vector_6a07___destroy_vector, vector_7679, vector_87f0,
    vector_87f0__ConstructTransaction, vector_98fb, vector_98fb___destroy_vector, vector_AddressRegion,
    vector_AddressRegion__ConstructTransaction, vector_Allocation__ConstructTransaction, vector_BasePage_ptr,
    vector_BasePage_ptr__ConstructTransaction, vector_BaselineCompilerTask,
    vector_BasicBlock_ptr__ConstructTransaction, vector_BigO, vector_BigO__ConstructTransaction, vector_BigUnit,
    vector_BuiltinLookupEntry, vector_BuiltinLookupEntry__ConstructTransaction, vector_CachedDebuggingCode,
    vector_CachedDebuggingCode__ConstructTransaction, vector_CachedDebuggingCode___destroy_vector,
    vector_CanonicalTypeIndex__ConstructTransaction, vector_CaseInfo, vector_CaseInfo__ConstructTransaction,
    vector_CodeCommentEntry, vector_CodeCommentEntry___destroy_vector, vector_CodeEntry_ptr, vector_CompiledWasmModule,
    vector_CompiledWasmModule___destroy_vector, vector_ConcurrentMajorSweeper, vector_ConcurrentMinorSweeper,
    vector_ContainerState, vector_ContextChainElement, vector_ContextChainElement___destroy_vector,
    vector_ContextWorklistPair, vector_ContextWorklistPair___destroy_vector, vector_CoverageBlock,
    vector_CoverageBlock__ConstructTransaction, vector_CoverageFunction, vector_CoverageFunction___destroy_vector,
    vector_CoverageScript, vector_CoverageScript___destroy_vector, vector_CpuProfileDeoptFrame,
    vector_CpuProfileDeoptFrame__ConstructTransaction, vector_CpuProfileDeoptInfo,
    vector_CpuProfileDeoptInfo___destroy_vector, vector_CustomSectionOffset, vector_CustomSpaceIndex,
    vector_DebugSymbols, vector_DeferredCodeInfo_ptr, vector_DelayedEntry, vector_DelayedEntry___destroy_vector,
    vector_DeoptimizationLiteral, vector_DeoptimizationLiteral__ConstructTransaction,
    vector_DeoptimizationLiteral___destroy_vector, vector_DeserializationUnit,
    vector_DeserializationUnit__ConstructTransaction, vector_DeserializationUnit___destroy_vector,
    vector_DirectHandleUnchecked_Object__ConstructTransaction, vector_DisassemblyChunk,
    vector_DisassemblyChunk__ConstructTransaction, vector_DisassemblyChunk___destroy_vector,
    vector_ElementOfImplCorpusType, vector_ElementOfImplCorpusType__ConstructTransaction,
    vector_ElementOfImplCorpusType___destroy_vector, vector_EntryBuilder, vector_EntryBuilder___destroy_vector,
    vector_EntryInfo, vector_EntryMirror, vector_EntryMirror___destroy_vector, vector_EntrySourceLocation,
    vector_EnvelopeEncoder, vector_ExportData, vector_ExternalPointerRegistryEntry, vector_Flag__ConstructTransaction,
    vector_FunctionLiteral_ptr, vector_FunctionLiteral_ptr__ConstructTransaction, vector_Global_Object,
    vector_Global_Script, vector_Global_String_, vector_Handle_BytecodeArray, vector_Handle_HeapObject,
    vector_Handle_JSFunction, vector_Handle_JSTypedArray, vector_Handle_NativeContext, vector_Handle_Object,
    vector_Handle_Object__ConstructTransaction, vector_Handle_PrototypeInfo, vector_Handle_Script,
    vector_Handle_SharedFunctionInfo, vector_HeapGraphEdge_ptr__ConstructTransaction, vector_HeapStatsUpdate,
    vector_ICInfo, vector_ICInfo__ConstructTransaction, vector_ICInfo___destroy_vector, vector_InternalPropertyMirror,
    vector_InternalPropertyMirror___destroy_vector, vector_IsCompiledScope,
    vector_JSDispatchHandle__ConstructTransaction, vector_JsType, vector_JsType__ConstructTransaction,
    vector_JumpTableInfoEntry, vector_LayoutDescription, vector_LayoutDescription__ConstructTransaction,
    vector_LiftoffVarState__ConstructTransaction, vector_Line, vector_LineTick, vector_LineTick__ConstructTransaction,
    vector_Local, vector_LocalUnchecked_Message__ConstructTransaction,
    vector_LocalUnchecked_Module__ConstructTransaction, vector_LocalUnchecked_Value,
    vector_LocalUnchecked_Value__ConstructTransaction, vector_Local_Value, vector_Local___destroy_vector,
    vector_Locale, vector_Locale___destroy_vector, vector_LoopHeader, vector_LoopUsedNodes,
    vector_LoopUsedNodes___destroy_vector, vector_MachineType, vector_MarkingItem, vector_MeasureUnit,
    vector_MeasureUnit__ConstructTransaction, vector_MeasureUnit___destroy_vector, vector_ModuleTypeIndex,
    vector_ModuleTypeIndex__ConstructTransaction, vector_MoveOperands_ptr, vector_MutablePage_ptr,
    vector_MutablePage_ptr__ConstructTransaction, vector_NameMap, vector_NameMap__ConstructTransaction,
    vector_NameMap___destroy_vector, vector_NonblockingPriorityUnit, vector_NumberFormatSpan,
    vector_ObjectStatsEntry__ConstructTransaction, vector_PageMemoryRegion_ptr, vector_PageStatistics,
    vector_PageStatistics___destroy_vector, vector_Part, vector_Part___destroy_vector, vector_PatternData,
    vector_PatternData___destroy_vector, vector_PatternItem, vector_PatternItem__ConstructTransaction,
    vector_PatternItem___destroy_vector, vector_PatternMap, vector_PatternMap__ConstructTransaction,
    vector_PatternMap___destroy_vector, vector_PerClientSafepointData, vector_PerClientSafepointData___destroy_vector,
    vector_PooledPage, vector_PooledPage__ConstructTransaction, vector_PooledPage___destroy_vector,
    vector_PooledVirtualMemory, vector_PooledVirtualMemory__ConstructTransaction,
    vector_PooledVirtualMemory___destroy_vector, vector_Position, vector_PreFinalizer, vector_PrivateMember,
    vector_PrivatePropertyMirror, vector_PrivatePropertyMirror___destroy_vector, vector_ProfileDescriptor,
    vector_ProfileDescriptor___destroy_vector, vector_PropertyDescriptor,
    vector_PropertyDescriptor__ConstructTransaction, vector_PropertyDescriptor___destroy_vector, vector_PropertyMirror,
    vector_PropertyMirror___destroy_vector, vector_ReadOnlyPage_ptr__ConstructTransaction, vector_Sample,
    vector_Sample__ConstructTransaction, vector_Sampler_ptr, vector_SerializableContext,
    vector_SerializeEmbedderFieldsCallback, vector_SerializeEmbedderFieldsCallback__ConstructTransaction,
    vector_SharedFunctionInfoAndCount, vector_SmallVector_OpIndex_2,
    vector_SmallVector_OpIndex_2__ConstructTransaction, vector_SmallVector_OpIndex_2___destroy_vector,
    vector_SnapshotData_ptr, vector_SourcePositionInfo, vector_SpaceStatistics,
    vector_SpaceStatistics___destroy_vector, vector_SpillSlotInfo, vector_StackTraceDebugDetails,
    vector_StackTraceDebugDetails___destroy_vector, vector_StartupData, vector_Stream, vector_String16,
    vector_String16__ConstructTransaction, vector_String16___destroy_vector, vector_SweptPageState,
    vector_SweptPageState___destroy_vector, vector_TaggedImpl_1_usize, vector_TaggedImpl_1_usize__ConstructTransaction,
    vector_Tagged_Context, vector_Tagged_Context__ConstructTransaction, vector_Tagged_HeapObject,
    vector_Tagged_HeapObject__ConstructTransaction, vector_Tagged_SharedFunctionInfo, vector_Tagged_WeakArrayList,
    vector_TimeInterval, vector_TracedNodeBlock_ptr__ConstructTransaction, vector_TrustedPointerRegistryEntry,
    vector_Type, vector_TypeDefinition, vector_TypeDefinition__ConstructTransaction, vector_Type__ConstructTransaction,
    vector_UnicodeString, vector_UnicodeString__ConstructTransaction, vector_UnicodeString___destroy_vector,
    vector_UniqueArray_i8, vector_UniqueArray_i8__ConstructTransaction, vector_UniqueArray_i8___destroy_vector,
    vector_UnpublishedWasmCode, vector_UnpublishedWasmCode__ConstructTransaction,
    vector_UnpublishedWasmCode___destroy_vector, vector_V8StackFrame, vector_V8StackTraceId, vector_V8URLBreakpoint,
    vector_ValueType, vector_ValueType__ConstructTransaction, vector_Variable_ptr__ConstructTransaction,
    vector_Vector_const_i8, vector_VirtualMemory, vector_VirtualMemory___destroy_vector, vector_VirtualObject_ptr,
    vector_WasmCode_ptr, vector_WasmCode_ptr__ConstructTransaction, vector_WasmCompilationResult,
    vector_WasmCompilationResult___destroy_vector, vector_WasmCompilationUnit,
    vector_WasmCompilationUnit__ConstructTransaction, vector_WasmDataSegment, vector_WasmExport,
    vector_WasmExport__ConstructTransaction, vector_WasmFunction, vector_WasmFunctionBuilder_ptr,
    vector_WasmFunction__ConstructTransaction, vector_WasmInitExpr, vector_WasmMemory,
    vector_WasmMemory__ConstructTransaction, vector_WasmStringRefLiteral, vector_WasmTable, vector_WeakScriptHandle,
    vector_WeakScriptHandle___destroy_vector, vector_WireBytesRef, vector_WireBytesRef__ConstructTransaction,
    vector___state_i8, vector___state_i8___destroy_vector, vector_a11f, vector_a11f__ConstructTransaction, vector_aa30,
    vector_aa30__ConstructTransaction, vector_b469, vector_b469___destroy_vector, vector_b750,
    vector_bd4b__ConstructTransaction, vector_c341, vector_c41a, vector_c41a___destroy_vector, vector_c426,
    vector_c426__ConstructTransaction, vector_const_CompilationDependency_ptr,
    vector_const_CompilationDependency_ptr__ConstructTransaction, vector_const_CpuProfileNode_ptr,
    vector_const_ProfileNode_ptr, vector_const_i8_ptr, vector_const_i8_ptr__ConstructTransaction, vector_csub_match,
    vector_csub_match__ConstructTransaction, vector_d191, vector_d191___destroy_vector,
    vector_d3c3__ConstructTransaction, vector_db6f, vector_db6f___destroy_vector, vector_e9c6,
    vector_e9c6__ConstructTransaction, vector_f32, vector_f32__ConstructTransaction, vector_f59a,
    vector_f59a___destroy_vector, vector_f64, vector_f64__ConstructTransaction, vector_fc75, vector_fn,
    vector_fn__ConstructTransaction, vector_i16, vector_i16__ConstructTransaction, vector_i32,
    vector_i32__ConstructTransaction, vector_i32___destroy_vector, vector_i8, vector_i8__ConstructTransaction,
    vector_i8___destroy_vector, vector_i8_ptr, vector_isize, vector_isize__ConstructTransaction,
    vector_isize___destroy_vector, vector_iterator, vector_iterator__ConstructTransaction, vector_line_info_t,
    vector_pair_Global_Context_const_i8_ptr, vector_pair_Global_Context_const_i8_ptr___destroy_vector,
    vector_pair_VariableProxy_ptr_i32, vector_pair_VariableProxy_ptr_i32__ConstructTransaction,
    vector_pair_Variable_ptr_Variable_ptr, vector_pair_fn_void_ptr__ConstructTransaction, vector_pair_i32_Label_ptr,
    vector_pair_i32_String16, vector_pair_i32_String16___destroy_vector, vector_pair_i32_i32,
    vector_pair_i32_i32__ConstructTransaction, vector_pair_span_const_u8_member__ConstructTransaction,
    vector_pair_span_const_u8_span_const_u8, vector_pair_span_const_u8_span_const_u8__ConstructTransaction,
    vector_pair_string_f64, vector_pair_string_string, vector_pair_string_string__ConstructTransaction,
    vector_pair_string_string___destroy_vector, vector_pair_u32_CallTargetVector,
    vector_pair_u32_CallTargetVector___destroy_vector, vector_pair_u32_u32, vector_pair_u32_u32__ConstructTransaction,
    vector_pair_usize_NormalPage_ptr, vector_pair_usize_const_i8_ptr,
    vector_pair_usize_const_i8_ptr__ConstructTransaction, vector_pair_usize_u32, vector_pair_usize_usize,
    vector_shared_ptr_AsyncStackTrace, vector_shared_ptr_Global_Value__ConstructTransaction,
    vector_shared_ptr_NativeModule, vector_shared_ptr_StackFrame, vector_shared_ptr_StackFrame__ConstructTransaction,
    vector_shared_ptr_StackFrame___destroy_vector, vector_shared_ptr_V8DebuggerScript, vector_ssub_match,
    vector_ssub_match__ConstructTransaction, vector_string, vector_string__ConstructTransaction,
    vector_string___destroy_vector, vector_string_view, vector_string_view__ConstructTransaction, vector_thread,
    vector_thread___destroy_vector, vector_tuple_Flag_ptr_Flag_ptr, vector_tuple_u32_u32_u32, vector_u16,
    vector_u16__ConstructTransaction, vector_unique_ptr_AsyncCompileJob,
    vector_unique_ptr_AsyncCompileJob___destroy_vector, vector_unique_ptr_BaseSpace,
    vector_unique_ptr_BaseSpace___destroy_vector, vector_unique_ptr_BlockVector,
    vector_unique_ptr_BlockVector___destroy_vector, vector_unique_ptr_BreakLocation,
    vector_unique_ptr_BreakLocation___destroy_vector, vector_unique_ptr_CallArgument,
    vector_unique_ptr_CallArgument___destroy_vector, vector_unique_ptr_CoverageRange,
    vector_unique_ptr_CoverageRange___destroy_vector, vector_unique_ptr_CpuProfile,
    vector_unique_ptr_CpuProfile___destroy_vector, vector_unique_ptr_CustomSpaceBase,
    vector_unique_ptr_CustomSpaceBase___destroy_vector, vector_unique_ptr_DebugSymbols,
    vector_unique_ptr_DebugSymbols___destroy_vector, vector_unique_ptr_EntryPreview,
    vector_unique_ptr_EntryPreview___destroy_vector, vector_unique_ptr_Evacuator,
    vector_unique_ptr_Evacuator___destroy_vector, vector_unique_ptr_FunctionCoverage,
    vector_unique_ptr_FunctionCoverage___destroy_vector, vector_unique_ptr_HeapSnapshot,
    vector_unique_ptr_HeapSnapshot___destroy_vector, vector_unique_ptr_Inspectable,
    vector_unique_ptr_Inspectable__ConstructTransaction, vector_unique_ptr_Inspectable___destroy_vector,
    vector_unique_ptr_Location, vector_unique_ptr_LocationRange, vector_unique_ptr_LocationRange___destroy_vector,
    vector_unique_ptr_Location___destroy_vector, vector_unique_ptr_Node, vector_unique_ptr_Node___destroy_vector,
    vector_unique_ptr_ParallelItem, vector_unique_ptr_ParallelItem___destroy_vector,
    vector_unique_ptr_PositionTickInfo, vector_unique_ptr_PositionTickInfo___destroy_vector,
    vector_unique_ptr_ProfileNode, vector_unique_ptr_ProfileNode___destroy_vector,
    vector_unique_ptr_PropertyDescriptor, vector_unique_ptr_PropertyDescriptor___destroy_vector,
    vector_unique_ptr_PropertyPreview, vector_unique_ptr_PropertyPreview___destroy_vector, vector_unique_ptr_QueueImpl,
    vector_unique_ptr_QueueImpl___destroy_vector, vector_unique_ptr_RemoteObject,
    vector_unique_ptr_RemoteObject___destroy_vector, vector_unique_ptr_ResolvedBreakpoint,
    vector_unique_ptr_ResolvedBreakpoint___destroy_vector, vector_unique_ptr_Scavenger,
    vector_unique_ptr_Scavenger___destroy_vector, vector_unique_ptr_Scope, vector_unique_ptr_Scope___destroy_vector,
    vector_unique_ptr_ScriptCoverage, vector_unique_ptr_ScriptCoverage___destroy_vector,
    vector_unique_ptr_ScriptPosition, vector_unique_ptr_ScriptPosition___destroy_vector, vector_unique_ptr_StackMemory,
    vector_unique_ptr_StackMemory___destroy_vector, vector_unique_ptr_Task, vector_unique_ptr_TaskState,
    vector_unique_ptr_TaskState___destroy_vector, vector_unique_ptr_Task__ConstructTransaction,
    vector_unique_ptr_Task___destroy_vector, vector_unique_ptr_TraceBufferChunk,
    vector_unique_ptr_TraceBufferChunk__ConstructTransaction, vector_unique_ptr_TraceBufferChunk___destroy_vector,
    vector_unique_ptr_UpdatingItem, vector_unique_ptr_UpdatingItem___destroy_vector,
    vector_unique_ptr_V8DebuggerScript, vector_unique_ptr_V8DebuggerScript___destroy_vector, vector_unique_ptr_Value,
    vector_unique_ptr_Value___destroy_vector, vector_unique_ptr_WasmCode, vector_unique_ptr_WasmCode___destroy_vector,
    vector_unique_ptr_WorkerThread, vector_unique_ptr_WorkerThread___destroy_vector, vector_unique_ptr_i8_array,
    vector_usize_StrongRootAllocator_usize___destroy_vector, vector_vector_Node_ptr__ConstructTransaction,
    vector_vector_Part, vector_vector_Part___destroy_vector, vector_vector_ValueType,
    vector_vector_ValueType__ConstructTransaction, vector_vector_u16, vector_vector_u16__ConstructTransaction,
    vector_vector_u8, vector_vector_u8__ConstructTransaction, vector_vector_u8___destroy_vector,
    vector_void_ptr__ConstructTransaction, vector_weak_ptr_NativeModule, vector_weak_ptr_NativeModule___destroy_vector,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::regex::{__state_i8, sub_match};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tuple::{tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize};
use crate::lib::unordered_map::unordered_map_9342;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::opaque::{SharedFlagTag, ValidationFlagTag};
use crate::src::ast::ast::VariableProxy;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__algorithm::copy::{__copy_0578, __copy_43e5, __copy_6de6, __copy_const_string_ptr_5f27};
use crate::src::copies::lib::__algorithm::copy_n::{
    __copy_n_372f, __copy_n_39f5, __copy_n_3ce5, __copy_n_4e0d, __copy_n_52a0, __copy_n_5cf5, __copy_n_6447,
    __copy_n_7a8a, __copy_n_c50d, __copy_n_d37e,
};
use crate::src::copies::lib::__algorithm::fill_n::fill_n_csub_match_ptr_usize_csub_match;
use crate::src::copies::lib::__algorithm::move_::{
    move__1907, move__211a, move__536f, move__75ca, move__7932, move__824c, move__89fb,
    move__PooledPage_ptr_PooledPage_ptr, move__String16_ptr_String16_ptr, move__ab07, move__addd,
    move__string_ptr_string_ptr,
};
use crate::src::copies::lib::__algorithm::move_backward::{
    move_backward_215c, move_backward_2515, move_backward_511e, move_backward_5b2c, move_backward_5b5a,
    move_backward_95f7, move_backward_PooledPage_ptr_PooledPage_ptr, move_backward_ed48, move_backward_f0c5,
    move_backward_string_ptr_string_ptr,
};
use crate::src::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_0028, __uninitialized_allocator_copy_0752, __uninitialized_allocator_copy_11a0,
    __uninitialized_allocator_copy_17f8, __uninitialized_allocator_copy_55f9, __uninitialized_allocator_copy_694b,
    __uninitialized_allocator_copy_6ad0, __uninitialized_allocator_copy_80b4, __uninitialized_allocator_copy_934d,
    __uninitialized_allocator_copy_ab65, __uninitialized_allocator_copy_allocator_i32_8e95,
    __uninitialized_allocator_copy_allocator_string_5bc5, __uninitialized_allocator_copy_allocator_string_8b3b,
    __uninitialized_allocator_copy_allocator_string_fb62, __uninitialized_allocator_copy_allocator_u16_0f4a,
    __uninitialized_allocator_copy_allocator_u16_baf2, __uninitialized_allocator_copy_allocator_u8_9747,
    __uninitialized_allocator_copy_allocator_u8_a712, __uninitialized_allocator_copy_allocator_u8_be6a,
    __uninitialized_allocator_copy_allocator_u8_d3ba, __uninitialized_allocator_copy_allocator_u8_e5a3,
    __uninitialized_allocator_copy_b6cf, __uninitialized_allocator_copy_b896, __uninitialized_allocator_copy_f3e6,
};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::cppgc_internal::sweeper::{SweepingState, SweepingState_SweptPageState};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_GCType, GCCallbacks_CallbackData,
};
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::minor_mark_sweep::{
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry,
};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::slot_set::{SlotSet, SlotType, TypedSlotSet};
use crate::src::heap::sweeper::{Sweeper, Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
use crate::src::ic::ic_stats::ICInfo;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::parsing::scanner_character_streams::{
    Utf8ExternalStreamingStream_Chunk, Utf8ExternalStreamingStream_StreamPosition,
};
use crate::src::profiler::heap_snapshot_generator::{
    EntrySourceLocation, HeapObjectsMap_EntryInfo, HeapObjectsMap_TimeInterval,
};
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_d881_CompactionResult;
use crate::src::sandbox::external_pointer_table::SegmentsIterator_Segment_CompactionResult_Stream;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder_Line;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{
    AdaptiveMap, CallTarget, TypeDefinition, WasmDataSegment, WasmFunction, WasmMemory, WasmStringRefLiteral,
    WasmTable, WireBytesRef,
};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;

impl rt::Destroy for __Cr_vector_Entry_489b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_489b9) { __Cr_vector_Entry_489b9::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Entry_7506d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_7506d) { __Cr_vector_Entry_7506d::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Entry_ee66f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_ee66f) { __Cr_vector_Entry_ee66f::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_LoopHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LoopHeader) { vector_LoopHeader::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_StackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StackTraceDebugDetails) { vector_StackTraceDebugDetails::__Cr_dtor_b87d9(this) }
}

impl rt::Destroy for vector_BigO {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BigO) { vector_BigO::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i8_ptr) { vector_i8_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i8) { vector_i8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_u16) { vector_u16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_i8_ptr) { vector_const_i8_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_CpuProfileNode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_CpuProfileNode_ptr) {
        vector_const_CpuProfileNode_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_1de1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1de1) { vector_1de1::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_ProfileNode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ProfileNode_ptr) { vector_const_ProfileNode_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_CompilationDependency_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_CompilationDependency_ptr) {
        vector_const_CompilationDependency_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_CustomSpaceIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CustomSpaceIndex) { vector_CustomSpaceIndex::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for SpaceStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceStates) { SpaceStates::__Cr_dtor_7963e(this) }
}

impl rt::Destroy for vector_BasePage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BasePage_ptr) { vector_BasePage_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PageMemoryRegion_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PageMemoryRegion_ptr) { vector_PageMemoryRegion_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PreFinalizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PreFinalizer) { vector_PreFinalizer::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f64) { vector_f64::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f32) { vector_f32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Locale) { vector_Locale::__Cr_dtor_fb9c7(this) }
}

impl rt::Destroy for vector_MeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MeasureUnit) { vector_MeasureUnit::__Cr_dtor_64358(this) }
}

impl rt::Destroy for vector_UnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UnicodeString) { vector_UnicodeString::__Cr_dtor_60da4(this) }
}

impl rt::Destroy for vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32) { vector_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_isize) { vector_isize::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_JsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JsType) { vector_JsType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i16) { vector_i16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_e9c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e9c6) { vector_e9c6::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_87f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_87f0) { vector_87f0::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector___state_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector___state_i8) { vector___state_i8::__Cr_dtor_64f38(this) }
}

impl rt::Destroy for vector_035c {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_035c) { vector_035c::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_i32_i32) { vector_pair_i32_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_i32_Label_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_i32_Label_ptr) { vector_pair_i32_Label_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_i32_String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_i32_String16) { vector_pair_i32_String16::__Cr_dtor_63c7e(this) }
}

impl rt::Destroy for vector_3722 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3722) { vector_3722::__Cr_dtor_04d41(this) }
}

impl rt::Destroy for vector_98fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_98fb) { vector_98fb::__Cr_dtor_82f55(this) }
}

impl rt::Destroy for vector_pair_string_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_f64) { vector_pair_string_f64::__Cr_dtor_b8547(this) }
}

impl rt::Destroy for vector_pair_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_u32) { vector_pair_u32_u32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_usize_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_usize_u32) { vector_pair_usize_u32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_usize_usize) { vector_pair_usize_usize::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_usize_NormalPage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_usize_NormalPage_ptr) {
        vector_pair_usize_NormalPage_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_pair_Global_Context_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_Global_Context_const_i8_ptr) {
        vector_pair_Global_Context_const_i8_ptr::__Cr_dtor_a8fef(this)
    }
}

impl rt::Destroy for vector_4606 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4606) { vector_4606::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_7679 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7679) { vector_7679::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_61ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_61ba) { vector_61ba::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_b750 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_b750) { vector_b750::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_Variable_ptr_Variable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_Variable_ptr_Variable_ptr) {
        vector_pair_Variable_ptr_Variable_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_b469 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_b469) { vector_b469::__Cr_dtor_a9731(this) }
}

impl rt::Destroy for __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_shared_ptr_BackingStore_3182a) {
        __Cr_vector_shared_ptr_BackingStore_3182a::__Cr_dtor_9a447(this)
    }
}

impl rt::Destroy for __Cr_vector_shared_ptr_BackingStore_ac584 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_shared_ptr_BackingStore_ac584) {
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_dtor_9a447(this)
    }
}

impl rt::Destroy for vector_shared_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_NativeModule) {
        vector_shared_ptr_NativeModule::__Cr_dtor_9a447(this)
    }
}

impl rt::Destroy for vector_shared_ptr_StackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_StackFrame) { vector_shared_ptr_StackFrame::__Cr_dtor_9a447(this) }
}

impl rt::Destroy for vector_shared_ptr_V8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_V8DebuggerScript) {
        vector_shared_ptr_V8DebuggerScript::__Cr_dtor_9a447(this)
    }
}

impl rt::Destroy for vector_string_view {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string_view) { vector_string_view::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_c426 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c426) { vector_c426::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_a11f {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a11f) { vector_a11f::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_tuple_u32_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_u32_u32_u32) { vector_tuple_u32_u32_u32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_tuple_Flag_ptr_Flag_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_Flag_ptr_Flag_ptr) {
        vector_tuple_Flag_ptr_Flag_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_4946 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4946) { vector_4946::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_unique_ptr_i8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_i8_array) { vector_unique_ptr_i8_array::__Cr_dtor_34f7f(this) }
}

impl rt::Destroy for vector_unique_ptr_CustomSpaceBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_CustomSpaceBase) {
        vector_unique_ptr_CustomSpaceBase::__Cr_dtor_659fa(this)
    }
}

impl rt::Destroy for vector_unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Task) { vector_unique_ptr_Task::__Cr_dtor_e2099(this) }
}

impl rt::Destroy for vector_unique_ptr_Evacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Evacuator) { vector_unique_ptr_Evacuator::__Cr_dtor_801aa(this) }
}

impl rt::Destroy for vector_unique_ptr_Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Scavenger) { vector_unique_ptr_Scavenger::__Cr_dtor_fe1fe(this) }
}

impl rt::Destroy for vector_d191 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_d191) { vector_d191::__Cr_dtor_f84ef(this) }
}

impl rt::Destroy for vector_unique_ptr_UpdatingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_UpdatingItem) {
        vector_unique_ptr_UpdatingItem::__Cr_dtor_944fd(this)
    }
}

impl rt::Destroy for vector_unique_ptr_AsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_AsyncCompileJob) {
        vector_unique_ptr_AsyncCompileJob::__Cr_dtor_b327c(this)
    }
}

impl rt::Destroy for vector_unique_ptr_V8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_V8DebuggerScript) {
        vector_unique_ptr_V8DebuggerScript::__Cr_dtor_9c5b8(this)
    }
}

impl rt::Destroy for __Cr_vector_unique_ptr_SearchMatch_93a89 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_unique_ptr_SearchMatch_93a89) {
        __Cr_vector_unique_ptr_SearchMatch_93a89::__Cr_dtor_95734(this)
    }
}

impl rt::Destroy for __Cr_vector_unique_ptr_SearchMatch_c7530 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_unique_ptr_SearchMatch_c7530) {
        __Cr_vector_unique_ptr_SearchMatch_c7530::__Cr_dtor_22b17(this)
    }
}

impl rt::Destroy for __Cr_vector_unique_ptr_Domain_6497c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_unique_ptr_Domain_6497c) {
        __Cr_vector_unique_ptr_Domain_6497c::__Cr_dtor_816a9(this)
    }
}

impl rt::Destroy for __Cr_vector_unique_ptr_Domain_d7375 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_unique_ptr_Domain_d7375) {
        __Cr_vector_unique_ptr_Domain_d7375::__Cr_dtor_c4c03(this)
    }
}

impl rt::Destroy for vector_6a07 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_6a07) { vector_6a07::__Cr_dtor_1dfed(this) }
}

impl rt::Destroy for vector_aa30 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_aa30) { vector_aa30::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_u16) { vector_vector_u16::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_Part {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Part) { vector_vector_Part::__Cr_dtor_4ac87(this) }
}

impl rt::Destroy for vector_weak_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_weak_ptr_NativeModule) { vector_weak_ptr_NativeModule::__Cr_dtor_8343c(this) }
}

impl rt::Destroy for __Cr_vector_Allocation_53012 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Allocation_53012) { __Cr_vector_Allocation_53012::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Sample {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Sample) { vector_Sample::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_CpuProfileDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CpuProfileDeoptFrame) { vector_CpuProfileDeoptFrame::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_LineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LineTick) { vector_LineTick::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Global_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Object) { vector_Global_Object::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for vector_Global_String_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_String_) { vector_Global_String_::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for vector_Global_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Script) { vector_Global_Script::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for vector_HeapStatsUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapStatsUpdate) { vector_HeapStatsUpdate::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_line_info_t {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_line_info_t) { vector_line_info_t::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Local_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Local_Value) { vector_Local_Value::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_StartupData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StartupData) { vector_StartupData::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_AddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AddressRegion) { vector_AddressRegion::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SmallVector_OpIndex_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SmallVector_OpIndex_2) { vector_SmallVector_OpIndex_2::__Cr_dtor_e435a(this) }
}

impl rt::Destroy for vector_Vector_const_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Vector_const_i8) { vector_Vector_const_i8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_BreakLocation_10815 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_BreakLocation_10815) {
        __Cr_vector_BreakLocation_10815::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_DebugSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DebugSymbols) { vector_DebugSymbols::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Part {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Part) { vector_Part::__Cr_dtor_dfaf5(this) }
}

impl rt::Destroy for vector_PatternData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PatternData) { vector_PatternData::__Cr_dtor_3829c(this) }
}

impl rt::Destroy for vector_PatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PatternItem) { vector_PatternItem::__Cr_dtor_26fd9(this) }
}

impl rt::Destroy for vector_PatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PatternMap) { vector_PatternMap::__Cr_dtor_a6f2b(this) }
}

impl rt::Destroy for vector_SharedFunctionInfoAndCount {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedFunctionInfoAndCount) {
        vector_SharedFunctionInfoAndCount::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for __Cr_vector_BreakLocation_dc3ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_BreakLocation_dc3ae) {
        __Cr_vector_BreakLocation_dc3ae::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_CodeEntry_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CodeEntry_ptr) { vector_CodeEntry_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for ProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileStackTrace) { ProfileStackTrace::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_CoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CoverageBlock) { vector_CoverageBlock::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_DeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DeoptimizationLiteral) { vector_DeoptimizationLiteral::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_BuiltinLookupEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinLookupEntry) { vector_BuiltinLookupEntry::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_LayoutDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LayoutDescription) { vector_LayoutDescription::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for FinalizeUnoptimizedCompilationDataList {
    #[inline(always)]
    unsafe fn destroy(this: *mut FinalizeUnoptimizedCompilationDataList) {
        FinalizeUnoptimizedCompilationDataList::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_FunctionLiteral_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FunctionLiteral_ptr) { vector_FunctionLiteral_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_HeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_HeapObject) { vector_Handle_HeapObject::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_JSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSFunction) { vector_Handle_JSFunction::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_JSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSTypedArray) { vector_Handle_JSTypedArray::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_NativeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_NativeContext) { vector_Handle_NativeContext::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_PrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_PrototypeInfo) { vector_Handle_PrototypeInfo::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Script) { vector_Handle_Script::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_SharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_SharedFunctionInfo) {
        vector_Handle_SharedFunctionInfo::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_IsCompiledScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_IsCompiledScope) { vector_IsCompiledScope::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Isolate_ptr_e5309 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Isolate_ptr_e5309) { __Cr_vector_Isolate_ptr_e5309::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_MachineType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MachineType) { vector_MachineType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PooledVirtualMemory) { vector_PooledVirtualMemory::__Cr_dtor_5b19b(this) }
}

impl rt::Destroy for vector_MutablePage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MutablePage_ptr) { vector_MutablePage_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_NormalPage_ptr_f8e8a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_NormalPage_ptr_f8e8a) {
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_NumberFormatSpan {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NumberFormatSpan) { vector_NumberFormatSpan::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PerClientSafepointData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PerClientSafepointData) { vector_PerClientSafepointData::__Cr_dtor_0051d(this) }
}

impl rt::Destroy for PinnedObjects {
    #[inline(always)]
    unsafe fn destroy(this: *mut PinnedObjects) { PinnedObjects::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PooledPage) { vector_PooledPage::__Cr_dtor_86f37(this) }
}

impl rt::Destroy for vector_Position {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Position) { vector_Position::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PrivateMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PrivateMember) { vector_PrivateMember::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PropertyDescriptor) { vector_PropertyDescriptor::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ExternalPointerRegistryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExternalPointerRegistryEntry) {
        vector_ExternalPointerRegistryEntry::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_TrustedPointerRegistryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TrustedPointerRegistryEntry) {
        vector_TrustedPointerRegistryEntry::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for __Cr_vector_Scope_ptr_7c8f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Scope_ptr_7c8f0) { __Cr_vector_Scope_ptr_7c8f0::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Segment_b0ef8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Segment_b0ef8) { __Cr_vector_Segment_b0ef8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Segment_1f246 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Segment_1f246) { __Cr_vector_Segment_1f246::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Segment_ad8aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Segment_ad8aa) { __Cr_vector_Segment_ad8aa::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Segment_33801 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Segment_33801) { __Cr_vector_Segment_33801::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SerializeEmbedderFieldsCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SerializeEmbedderFieldsCallback) {
        vector_SerializeEmbedderFieldsCallback::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_SnapshotData_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SnapshotData_ptr) { vector_SnapshotData_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SourcePositionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourcePositionInfo) { vector_SourcePositionInfo::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Tagged_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_Context) { vector_Tagged_Context::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Tagged_HeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_HeapObject) { vector_Tagged_HeapObject::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Tagged_SharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_SharedFunctionInfo) {
        vector_Tagged_SharedFunctionInfo::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_Tagged_WeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_WeakArrayList) { vector_Tagged_WeakArrayList::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_iterator) { vector_iterator::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Variable_ptr_71979 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Variable_ptr_71979) {
        __Cr_vector_Variable_ptr_71979::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_MarkingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MarkingItem) { vector_MarkingItem::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_BasicBlock_ptr_8c753 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_BasicBlock_ptr_8c753) {
        __Cr_vector_BasicBlock_ptr_8c753::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_CaseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CaseInfo) { vector_CaseInfo::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Edge_bf4dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Edge_bf4dd) { __Cr_vector_Edge_bf4dd::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_MoveOperands_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MoveOperands_ptr) { vector_MoveOperands_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Node_ptr_6063a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr_6063a) { __Cr_vector_Node_ptr_6063a::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Type) { vector_Type::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_BasicBlock_ptr_65289 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_BasicBlock_ptr_65289) {
        __Cr_vector_BasicBlock_ptr_65289::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_DeferredCodeInfo_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DeferredCodeInfo_ptr) { vector_DeferredCodeInfo_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_VirtualObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_VirtualObject_ptr) { vector_VirtualObject_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_CustomSectionOffset {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CustomSectionOffset) { vector_CustomSectionOffset::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Entry_37bb5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_37bb5) { __Cr_vector_Entry_37bb5::__Cr_dtor_d0f13(this) }
}

impl rt::Destroy for __Cr_vector_Value_ee7f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Value_ee7f6) { __Cr_vector_Value_ee7f6::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_DeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DeserializationUnit) { vector_DeserializationUnit::__Cr_dtor_82f18(this) }
}

impl rt::Destroy for vector_ModuleTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ModuleTypeIndex) { vector_ModuleTypeIndex::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_UnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UnpublishedWasmCode) { vector_UnpublishedWasmCode::__Cr_dtor_31be4(this) }
}

impl rt::Destroy for vector_ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ValueType) { vector_ValueType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmCode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCode_ptr) { vector_WasmCode_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCompilationResult) { vector_WasmCompilationResult::__Cr_dtor_2d2a4(this) }
}

impl rt::Destroy for vector_WasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCompilationUnit) { vector_WasmCompilationUnit::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmExport {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmExport) { vector_WasmExport::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmFunctionBuilder_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmFunctionBuilder_ptr) {
        vector_WasmFunctionBuilder_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_WasmInitExpr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmInitExpr) { vector_WasmInitExpr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Sampler_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Sampler_ptr) { vector_Sampler_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_EntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EntryMirror) { vector_EntryMirror::__Cr_dtor_70e7d(this) }
}

impl rt::Destroy for vector_InternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_InternalPropertyMirror) { vector_InternalPropertyMirror::__Cr_dtor_ce49b(this) }
}

impl rt::Destroy for vector_PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PrivatePropertyMirror) { vector_PrivatePropertyMirror::__Cr_dtor_52c8d(this) }
}

impl rt::Destroy for vector_PropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PropertyMirror) { vector_PropertyMirror::__Cr_dtor_9dbb1(this) }
}

impl rt::Destroy for vector_String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_String16) { vector_String16::__Cr_dtor_2ee67(this) }
}

impl rt::Destroy for vector_V8StackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_V8StackFrame) { vector_V8StackFrame::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_V8URLBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_V8URLBreakpoint) { vector_V8URLBreakpoint::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_fn) { vector_fn::__Cr_dtor_6810b(this) }
}

impl __Cr_vector_e8887<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn new(__a: StrongRootAllocator_usize) -> Self {
        Self { __layout_: __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::new(__a) }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4674e(this: *mut Self) {
        vector_usize_StrongRootAllocator_usize___destroy_vector::__Cr_call_c655b(
            &mut vector_usize_StrongRootAllocator_usize___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__empty(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut usize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).__Cr_op_index_isize_const_5890f(-1)
    }

    #[inline]
    pub unsafe fn push_back_usize_ref(this: *mut Self, __x: *mut usize) { Self::emplace_back_usize(this, __x); }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize(this: *mut Self, __args: *mut usize) -> *mut usize {
        rt::local!(v, __Cr___split_buffer_70ae5<usize, StrongRootAllocator_usize>);
        __Cr___split_buffer_70ae5::<usize, StrongRootAllocator_usize>::ctor_StrongRootAllocator_usize_ref(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::end(
            v as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
        );
        allocator_traits::<StrongRootAllocator_usize>::__Cr_construct_T_T_T_361_17111::<
            *mut StrongRootAllocator_usize,
            usize,
        >(
            __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_e9f3f::<usize, StrongRootAllocator_usize>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_e9f3f<usize, StrongRootAllocator_usize>,
            end,
        );
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize(this: *mut Self, __args: *mut usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<StrongRootAllocator_usize>::__Cr_construct_T_T_T_361_17111::<
                *mut StrongRootAllocator_usize,
                usize,
            >(
                __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_usize(this, __args);
        }
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_791fc(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_i8_allocator_i8::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i8___destroy_vector>(
            &raw mut guard,
            vector_i8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_usize_6579b(this, __n);
        }
        __exception_guard_noexceptions::<vector_i8___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_6579b(this: *mut Self, __n: usize) {
        let mut tx = vector_i8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const i8 != new_end {
            allocator_traits::<allocator<i8>>::construct_i8_0(
                *__vector_layout_i8_allocator_i8::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl SpaceStates {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_b202f(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_SweepingState_6bb8::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<SpaceStates___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<SpaceStates___destroy_vector>(
            &raw mut guard,
            SpaceStates___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_0b8c5(this, __n);
        }
        __exception_guard_noexceptions::<SpaceStates___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7963e(this: *mut Self) {
        SpaceStates___destroy_vector::__Cr_call_66d1b(&mut SpaceStates___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_SpaceStates_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_SpaceStates_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_clear_16cfd(this: *mut Self) {
        Self::__base_destruct_at_end_SweepingState_ptr(
            this,
            __vector_layout_SweepingState_6bb8::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SweepingState_ptr(this: *mut Self, __new_last: *mut SweepingState) {
        let mut soon_to_be_end = __vector_layout_SweepingState_6bb8::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<SweepingState>>::destroy_SweepingState_0(
                *__vector_layout_SweepingState_6bb8::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SweepingState_6bb8::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_63c84(this: *mut Self) {
        if !__vector_layout_SweepingState_6bb8::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_16cfd(this);
            allocator_traits::<allocator<SweepingState>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SweepingState_6bb8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SweepingState_6bb8::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_SweepingState_6bb8::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_0b8c5(this: *mut Self, __n: usize) {
        let mut tx = SpaceStates__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const SweepingState != new_end {
            allocator_traits::<allocator<SweepingState>>::construct_SweepingState_0(
                *__vector_layout_SweepingState_6bb8::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __move_assign_SpaceStates_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_63c84(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_SweepingState_6bb8::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_MeasureUnit {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_50735(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_MeasureUnit_399a::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_MeasureUnit___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_MeasureUnit___destroy_vector>(
            &raw mut guard,
            vector_MeasureUnit___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_14671(this, __n);
        }
        __exception_guard_noexceptions::<vector_MeasureUnit___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_64358(this: *mut Self) {
        vector_MeasureUnit___destroy_vector::__Cr_call_1f5e9(&mut vector_MeasureUnit___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_b0977(this: *mut Self) {
        Self::__base_destruct_at_end_MeasureUnit_ptr(
            this,
            __vector_layout_MeasureUnit_399a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_MeasureUnit_ptr(this: *mut Self, __new_last: *mut MeasureUnit) {
        let mut soon_to_be_end = __vector_layout_MeasureUnit_399a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MeasureUnit>>::destroy_MeasureUnit_0(
                *__vector_layout_MeasureUnit_399a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_MeasureUnit_399a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_14671(this: *mut Self, __n: usize) {
        let mut tx = vector_MeasureUnit__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const MeasureUnit != new_end {
            allocator_traits::<allocator<MeasureUnit>>::construct_MeasureUnit_0(
                *__vector_layout_MeasureUnit_399a::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_b679f(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_i32_allocator_i32::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32___destroy_vector>(
            &raw mut guard,
            vector_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_9f9f8(this, __n);
        }
        __exception_guard_noexceptions::<vector_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn ctor_6bf9(
        this: *mut Self,
        __first: __tree_const_iterator_i32_50d3,
        __last: __tree_const_iterator_i32_50d3,
    ) {
        (*this).__layout_ = __vector_layout_i32_allocator_i32::new();
        let n = __Cr_distance_T_T_73_ddf07::<i32, __Cr___tree_node_51565<i32>>(__first, __last) as usize;
        Self::__init_with_size_df45(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_df45(
        this: *mut Self,
        __first: __tree_const_iterator_i32_50d3,
        __last: __tree_const_iterator_i32_50d3,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32___destroy_vector>(
            &raw mut guard,
            vector_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_f697(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_9f9f8(this: *mut Self, __n: usize) {
        let mut tx = vector_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const i32 != new_end {
            allocator_traits::<allocator<i32>>::construct_i32_ptr::<allocator<i32>>(
                *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_f697(
        this: *mut Self,
        __first: __tree_const_iterator_i32_50d3,
        __last: __tree_const_iterator_i32_50d3,
        __n: usize,
    ) {
        let mut tx = vector_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_i32_8e95(
            __vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_d11df(this: *mut Self) -> *mut i32 {
        rt::local!(v, __Cr___split_buffer_03b59<i32>);
        __Cr___split_buffer_03b59::<i32>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_409a::end(v as *mut __split_buffer_size_layout_409a);
        allocator_traits::<allocator<i32>>::construct_i32_ptr::<allocator<i32>>(
            *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_409a::__set_sentinel(v as *mut __split_buffer_size_layout_409a, end);
        __vector_layout_i32_allocator_i32::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<i32>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_b65bd(this: *mut Self) -> *mut i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<i32>>::construct_i32_ptr::<allocator<i32>>(
                *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i32_allocator_i32::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_i32_allocator_i32::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_d11df(this);
        }
        __vector_layout_i32_allocator_i32::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_f75e0(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_9f9f8(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<i32>);
                __Cr___split_buffer_03b59::<i32>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<i32>::__Cr___construct_at_end_usize_a2b9e(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_i32_allocator_i32::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<i32>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_i32_allocator_i32::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_a00bb(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_isize_allocator_isize::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_isize___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_isize___destroy_vector>(
            &raw mut guard,
            vector_isize___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_77e4f(this, __n);
        }
        __exception_guard_noexceptions::<vector_isize___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_77e4f(this: *mut Self, __n: usize) {
        let mut tx = vector_isize__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const isize != new_end {
            allocator_traits::<allocator<isize>>::construct_isize_0(
                *__vector_layout_isize_allocator_isize::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_a6fc1(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_0592::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_shared_ptr_StackFrame___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_shared_ptr_StackFrame___destroy_vector>(
            &raw mut guard,
            vector_shared_ptr_StackFrame___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_d5456(this, __n);
        }
        __exception_guard_noexceptions::<vector_shared_ptr_StackFrame___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_shared_ptr_StackFrame_ptr(
        this: *mut Self,
        __new_last: *mut shared_ptr<StackFrame>,
    ) {
        Self::__Cr___base_destruct_at_end_T_e3019(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_d5456(this: *mut Self, __n: usize) {
        let mut tx = vector_shared_ptr_StackFrame__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const shared_ptr<StackFrame> != new_end {
            allocator_traits_allocator_shared_ptr_StackFrame::__Cr_construct_T_T_361_25b87(
                *__vector_layout_0592::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_shared_ptr_StackFrame_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const shared_ptr<StackFrame>>,
        __last: __wrap_iter<*const shared_ptr<StackFrame>>,
    ) -> __wrap_iter<*mut shared_ptr<StackFrame>> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<shared_ptr<StackFrame>>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_0592::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            shared_ptr<StackFrame>,
        >(
            __first, Self::begin(this)
        ));
        if !__Cr_op_eq_T_T_1f82b::<shared_ptr<StackFrame>>(__first, __last) {
            Self::__destruct_at_end_shared_ptr_StackFrame_ptr(
                this,
                move__ab07(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<shared_ptr<StackFrame>>(__last, __first)),
                    __vector_layout_0592::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_62ca4(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_0051::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ElementOfImplCorpusType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ElementOfImplCorpusType___destroy_vector>(
            &raw mut guard,
            vector_ElementOfImplCorpusType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_fac34(this, __n);
        }
        __exception_guard_noexceptions::<vector_ElementOfImplCorpusType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_usize_ref_dc848(this: *mut Self, __x: usize) {
        Self::emplace_back_usize_ref_1091(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_fac34(this: *mut Self, __n: usize) {
        let mut tx = vector_ElementOfImplCorpusType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const usize != new_end {
            allocator_traits::<allocator<usize>>::construct_usize_ptr::<allocator<usize>>(
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(this: *mut Self, __args: i32) -> *mut usize {
        rt::local!(v, __split_buffer_usize_3b9e);
        __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
        );
        allocator_traits::<allocator<usize>>::construct_usize_i32_0(
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
            end,
        );
        __vector_layout_0051::__Cr___relocate_T_1d32f::<__split_buffer_usize_3b9e>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, __args: i32) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::construct_usize_i32_0(
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0051::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32(this, __args);
        }
        __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_069e5(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_baca::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_SmallVector_OpIndex_2___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_SmallVector_OpIndex_2___destroy_vector>(
            &raw mut guard,
            vector_SmallVector_OpIndex_2___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_fae27(this, __n);
        }
        __exception_guard_noexceptions::<vector_SmallVector_OpIndex_2___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e435a(this: *mut Self) {
        vector_SmallVector_OpIndex_2___destroy_vector::__Cr_call_faa65(
            &mut vector_SmallVector_OpIndex_2___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_664b5(this: *mut Self) {
        Self::__base_destruct_at_end_SmallVector_OpIndex_2_ptr(
            this,
            __vector_layout_baca::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SmallVector_OpIndex_2_ptr(
        this: *mut Self,
        __new_last: *mut base_SmallVector_fb147<OpIndex, 2>,
    ) {
        let mut soon_to_be_end = __vector_layout_baca::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_SmallVector_OpIndex_2>::destroy_SmallVector_OpIndex_2_0(
                *__vector_layout_baca::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_baca::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_fae27(this: *mut Self, __n: usize) {
        let mut tx = vector_SmallVector_OpIndex_2__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const base_SmallVector_fb147<OpIndex, 2> != new_end {
            allocator_traits::<allocator_SmallVector_OpIndex_2>::construct_SmallVector_OpIndex_2_0(
                *__vector_layout_baca::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_55ef3(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_UniqueArray_i8_783f::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_UniqueArray_i8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_UniqueArray_i8___destroy_vector>(
            &raw mut guard,
            vector_UniqueArray_i8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_36b97(this, __n);
        }
        __exception_guard_noexceptions::<vector_UniqueArray_i8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_547c2(this: *mut Self) {
        vector_UniqueArray_i8___destroy_vector::__Cr_call_5da84(&mut vector_UniqueArray_i8___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e4b17(this: *mut Self) {
        Self::__base_destruct_at_end_UniqueArray_i8_ptr(
            this,
            __vector_layout_UniqueArray_i8_783f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_UniqueArray_i8_ptr(this: *mut Self, __new_last: *mut UniqueArray<i8>) {
        Self::__base_destruct_at_end_UniqueArray_i8_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_UniqueArray_i8_ptr(this: *mut Self, __new_last: *mut UniqueArray<i8>) {
        let mut soon_to_be_end = __vector_layout_UniqueArray_i8_783f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_UniqueArray_i8::destroy_UniqueArray_i8_0(
                *__vector_layout_UniqueArray_i8_783f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_UniqueArray_i8_783f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_36b97(this: *mut Self, __n: usize) {
        let mut tx = vector_UniqueArray_i8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const UniqueArray<i8> != new_end {
            allocator_traits_allocator_UniqueArray_i8::construct_UniqueArray_i8_0(
                *__vector_layout_UniqueArray_i8_783f::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_49da7(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_36b97(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<UniqueArray<i8>>);
                __Cr___split_buffer_03b59::<UniqueArray<i8>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_UniqueArray_i8_783f::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<UniqueArray<i8>>::__Cr___construct_at_end_usize_994c8(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_UniqueArray_i8_783f::__relocate___split_buffer_UniqueArray_i8_63a7_ref(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_UniqueArray_i8_ptr(
                this,
                __vector_layout_UniqueArray_i8_783f::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_48b41(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_4b24::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DeoptimizationLiteral___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DeoptimizationLiteral___destroy_vector>(
            &raw mut guard,
            vector_DeoptimizationLiteral___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_4325a(this, __n);
        }
        __exception_guard_noexceptions::<vector_DeoptimizationLiteral___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_4325a(this: *mut Self, __n: usize) {
        let mut tx = vector_DeoptimizationLiteral__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DeoptimizationLiteral != new_end {
            allocator_traits::<allocator<DeoptimizationLiteral>>::construct_DeoptimizationLiteral_0(
                *__vector_layout_4b24::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_ICInfo {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_98500(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_ICInfo_allocator_ICInfo::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ICInfo___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ICInfo___destroy_vector>(
            &raw mut guard,
            vector_ICInfo___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_7e2d8(this, __n);
        }
        __exception_guard_noexceptions::<vector_ICInfo___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_7e2d8(this: *mut Self, __n: usize) {
        let mut tx = vector_ICInfo__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const ICInfo != new_end {
            allocator_traits::<allocator<ICInfo>>::construct_ICInfo_0(
                *__vector_layout_ICInfo_allocator_ICInfo::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_PropertyDescriptor {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_3cf02(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_68b4::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_PropertyDescriptor___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_PropertyDescriptor___destroy_vector>(
            &raw mut guard,
            vector_PropertyDescriptor___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_d04a0(this, __n);
        }
        __exception_guard_noexceptions::<vector_PropertyDescriptor___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_d04a0(this: *mut Self, __n: usize) {
        let mut tx = vector_PropertyDescriptor__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const PropertyDescriptor != new_end {
            allocator_traits::<allocator<PropertyDescriptor>>::construct_PropertyDescriptor_0(
                *__vector_layout_68b4::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_StackTraceDebugDetails___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3bb51(this: *mut Self) {
        if !__vector_layout_6d66::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_StackTraceDebugDetails::__Cr_clear_e05ee((*this).__vec_);
            allocator_traits::<allocator<StackTraceDebugDetails>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6d66::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6d66::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_StackTraceDebugDetails::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PageStatistics___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_6e46e(this: *mut Self) {
        if !__vector_layout_PageStatistics_4102::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PageStatistics::__Cr_clear_1221b((*this).__vec_);
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PageStatistics_4102::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PageStatistics_4102::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PageStatistics::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SpaceStatistics___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a2710(this: *mut Self) {
        if !__vector_layout_SpaceStatistics_cb4d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SpaceStatistics::__Cr_clear_ce541((*this).__vec_);
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SpaceStatistics_cb4d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SpaceStatistics::capacity((*this).__vec_),
            );
        }
    }
}

impl SpaceStates___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_66d1b(this: *mut Self) {
        if !__vector_layout_SweepingState_6bb8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            SpaceStates::__Cr_clear_16cfd((*this).__vec_);
            allocator_traits::<allocator<SweepingState>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SweepingState_6bb8::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SweepingState_6bb8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                SpaceStates::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SweptPageState___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_94d38(this: *mut Self) {
        if !__vector_layout_SweptPageState_5d72::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SweptPageState::__Cr_clear_1c81a((*this).__vec_);
            allocator_traits::<allocator<SweepingState_SweptPageState>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SweptPageState_5d72::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SweptPageState_5d72::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SweptPageState::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Local___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_58908(this: *mut Self) {
        if !__vector_layout_Local_allocator_Local::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Local::__Cr_clear_7fe12((*this).__vec_);
            allocator_traits::<allocator_Local>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Local_allocator_Local::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Local_allocator_Local::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Local::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Locale___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_802db(this: *mut Self) {
        if !__vector_layout_Locale_allocator_Locale::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Locale::__Cr_clear_8a854((*this).__vec_);
            allocator_traits::<allocator<Locale>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Locale_allocator_Locale::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Locale_allocator_Locale::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Locale::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_MeasureUnit___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1f5e9(this: *mut Self) {
        if !__vector_layout_MeasureUnit_399a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_MeasureUnit::__Cr_clear_b0977((*this).__vec_);
            allocator_traits::<allocator<MeasureUnit>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_MeasureUnit_399a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_MeasureUnit_399a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_MeasureUnit::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_UnicodeString___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b412b(this: *mut Self) {
        if !__vector_layout_UnicodeString_02e3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_UnicodeString::__Cr_clear_11151((*this).__vec_);
            allocator_traits::<allocator<UnicodeString>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_UnicodeString_02e3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_UnicodeString_02e3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_UnicodeString::capacity((*this).__vec_),
            );
        }
    }
}

impl vector___state_i8___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4ddfd(this: *mut Self) {
        if !__vector_layout___state_i8_allocator___state_i8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector___state_i8::__Cr_clear_06ed8((*this).__vec_);
            allocator_traits::<allocator<__state_i8>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout___state_i8_allocator___state_i8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector___state_i8::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_i32_String16___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7eecd(this: *mut Self) {
        if !__vector_layout_6b70::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_i32_String16::__Cr_clear_63bf1((*this).__vec_);
            allocator_traits::<allocator_pair_i32_String16>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6b70::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6b70::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_i32_String16::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3722___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b0b2f(this: *mut Self) {
        if !__vector_layout_880d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3722::__Cr_clear_9775b((*this).__vec_);
            allocator_traits::<allocator<pair_9527>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_880d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_880d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3722::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_98fb___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_20406(this: *mut Self) {
        if !__vector_layout_e24e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_98fb::__Cr_clear_a335a((*this).__vec_);
            allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e24e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e24e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_98fb::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3d19___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d27f0(this: *mut Self) {
        if !__vector_layout_034c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3d19::__Cr_clear_3ed2b((*this).__vec_);
            allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_034c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_034c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3d19::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_string_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5de07(this: *mut Self) {
        if !__vector_layout_3c0c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_string_string::__Cr_clear_114c9((*this).__vec_);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3c0c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3c0c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_string_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_u32_CallTargetVector___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_98654(this: *mut Self) {
        if !__vector_layout_391c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_u32_CallTargetVector::__Cr_clear_d4646((*this).__vec_);
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_391c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_391c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_u32_CallTargetVector::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_Global_Context_const_i8_ptr___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e6713(this: *mut Self) {
        if !__vector_layout_c4ec::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_Global_Context_const_i8_ptr::__Cr_clear_81d1c((*this).__vec_);
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_c4ec::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_c4ec::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_Global_Context_const_i8_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_b469___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_aba7f(this: *mut Self) {
        if !__vector_layout_5424::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_b469::__Cr_clear_19507((*this).__vec_);
            allocator_traits::<allocator_772a>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5424::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5424::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_b469::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b9792(this: *mut Self) {
        if !__vector_layout_string_allocator_string::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_string::__Cr_clear_1091c((*this).__vec_);
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_string_allocator_string::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_thread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4d149(this: *mut Self) {
        if !__vector_layout_thread_allocator_thread::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_thread::__Cr_clear_77b0d((*this).__vec_);
            allocator_traits::<allocator<thread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_thread_allocator_thread::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_thread_allocator_thread::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_thread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CustomSpaceBase___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_162a5(this: *mut Self) {
        if !__vector_layout_d93b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CustomSpaceBase::__Cr_clear_edf0b((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d93b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d93b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CustomSpaceBase::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_BaseSpace___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5c797(this: *mut Self) {
        if !__vector_layout_ff46::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_BaseSpace::__Cr_clear_72309((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_BaseSpace>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ff46::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ff46::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_BaseSpace::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Node___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_65b12(this: *mut Self) {
        if !__vector_layout_unique_ptr_Node_6575::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Node::__Cr_clear_0b3bc((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Node>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Node_6575::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Node_6575::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Node::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Task___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e0611(this: *mut Self) {
        if !__vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Task::__Cr_clear_b990c((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Task::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ParallelItem___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_64959(this: *mut Self) {
        if !__vector_layout_4060::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ParallelItem::__Cr_clear_7d8ff((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ParallelItem>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4060::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4060::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ParallelItem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_TaskState___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f9310(this: *mut Self) {
        if !__vector_layout_cc9d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_TaskState::__Cr_clear_ae849((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_TaskState>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_cc9d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_cc9d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_TaskState::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CpuProfile___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9e1d1(this: *mut Self) {
        if !__vector_layout_a4d0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CpuProfile::__Cr_clear_8ba00((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CpuProfile>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a4d0::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a4d0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CpuProfile::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Evacuator___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cc564(this: *mut Self) {
        if !__vector_layout_6dcf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Evacuator::__Cr_clear_36423((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Evacuator>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6dcf::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6dcf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Evacuator::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_HeapSnapshot___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_6ec42(this: *mut Self) {
        if !__vector_layout_bb1f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_HeapSnapshot::__Cr_clear_b08e8((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_HeapSnapshot>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_bb1f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_bb1f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_HeapSnapshot::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Scavenger___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_75b04(this: *mut Self) {
        if !__vector_layout_0b6c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Scavenger::__Cr_clear_a7826((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Scavenger>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0b6c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0b6c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Scavenger::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_BlockVector___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a68a0(this: *mut Self) {
        if !__vector_layout_15cb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_BlockVector::__Cr_clear_392fa((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_BlockVector>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_15cb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_15cb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_BlockVector::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_d191___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d838e(this: *mut Self) {
        if !__vector_layout_8ac0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_d191::__Cr_clear_e7778((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8ac0::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8ac0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_d191::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_UpdatingItem___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4f7b5(this: *mut Self) {
        if !__vector_layout_d445::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_UpdatingItem::__Cr_clear_6f26e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_UpdatingItem>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d445::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d445::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_UpdatingItem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_QueueImpl___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_06336(this: *mut Self) {
        if !__vector_layout_1f9d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_QueueImpl::__Cr_clear_11c7d((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_QueueImpl>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_1f9d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1f9d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_QueueImpl::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_AsyncCompileJob___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_582da(this: *mut Self) {
        if !__vector_layout_92cf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_AsyncCompileJob::__Cr_clear_1421c((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_AsyncCompileJob>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_92cf::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_92cf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_AsyncCompileJob::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_f59a___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_724b7(this: *mut Self) {
        if !__vector_layout_ab1f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_f59a::__Cr_clear_8463a((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CompilationEventCallback>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ab1f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ab1f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_f59a::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_StackMemory___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_8cf22(this: *mut Self) {
        if !__vector_layout_884b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_StackMemory::__Cr_clear_a2482((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_StackMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_884b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_884b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_StackMemory::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_WasmCode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_75efd(this: *mut Self) {
        if !__vector_layout_d986::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_WasmCode::__Cr_clear_b7d32((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_WasmCode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d986::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d986::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_WasmCode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_WorkerThread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9bb39(this: *mut Self) {
        if !__vector_layout_7742::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_WorkerThread::__Cr_clear_f7412((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_WorkerThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_7742::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7742::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_WorkerThread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_TraceBufferChunk___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_46a13(this: *mut Self) {
        if !__vector_layout_5d24::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_TraceBufferChunk::__Cr_clear_896c3((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_TraceBufferChunk>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5d24::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5d24::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_TraceBufferChunk::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_V8DebuggerScript___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b719c(this: *mut Self) {
        if !__vector_layout_6ef3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_V8DebuggerScript::__Cr_clear_64633((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_V8DebuggerScript>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6ef3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6ef3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_V8DebuggerScript::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Inspectable___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0dff1(this: *mut Self) {
        if !__vector_layout_072c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Inspectable::__Cr_clear_da3f7((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_072c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_072c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Inspectable::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_SearchMatch___destroy_vector_33a18 {
    #[inline]
    pub unsafe fn __Cr_call_98428(this: *mut Self) {
        if !__vector_layout_9820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_SearchMatch_93a89::__Cr_clear_b210e((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_25ae3>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9820::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_SearchMatch_93a89::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_BreakLocation___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f42bd(this: *mut Self) {
        if !__vector_layout_ee36::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_BreakLocation::__Cr_clear_794ad((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_BreakLocation>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ee36::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ee36::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_BreakLocation::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_CallFrame___destroy_vector_92983 {
    #[inline]
    pub unsafe fn __Cr_call_8dbc3(this: *mut Self) {
        if !__vector_layout_fc34::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_CallFrame_38dbf::__Cr_clear_cf979((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_bd9ae>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fc34::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fc34::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_CallFrame_38dbf::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_DebugSymbols___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_916fc(this: *mut Self) {
        if !__vector_layout_cdc7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_DebugSymbols::__Cr_clear_d4c4c((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_DebugSymbols>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_cdc7::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_cdc7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_DebugSymbols::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Location___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_73a13(this: *mut Self) {
        if !__vector_layout_c352::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Location::__Cr_clear_b8364((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Location>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_c352::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_c352::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Location::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_LocationRange___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ad0cc(this: *mut Self) {
        if !__vector_layout_ec5d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_LocationRange::__Cr_clear_64e85((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_LocationRange>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ec5d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ec5d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_LocationRange::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ResolvedBreakpoint___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e93c6(this: *mut Self) {
        if !__vector_layout_e0e9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ResolvedBreakpoint::__Cr_clear_5f945((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ResolvedBreakpoint>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e0e9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e0e9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ResolvedBreakpoint::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Scope___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_32da5(this: *mut Self) {
        if !__vector_layout_unique_ptr_Scope_e60c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Scope::__Cr_clear_01da3((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Scope>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Scope_e60c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Scope_e60c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Scope::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ScriptPosition___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_dd0e2(this: *mut Self) {
        if !__vector_layout_21dc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ScriptPosition::__Cr_clear_1ff0f((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ScriptPosition>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_21dc::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_21dc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ScriptPosition::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_SearchMatch___destroy_vector_7f00f {
    #[inline]
    pub unsafe fn __Cr_call_0c483(this: *mut Self) {
        if !__vector_layout_a5d9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_SearchMatch_c7530::__Cr_clear_26f06((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_f5056>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a5d9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a5d9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_SearchMatch_c7530::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3a74___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2f37e(this: *mut Self) {
        if !__vector_layout_8b18::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3a74::__Cr_clear_de2e5((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CollectGarbageCallback>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8b18::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8b18::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3a74::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_002f___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_efea5(this: *mut Self) {
        if !__vector_layout_e031::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_002f::__Cr_clear_3ec1b((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileNode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e031::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e031::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_002f::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_c41a___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4072d(this: *mut Self) {
        if !__vector_layout_dc12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_c41a::__Cr_clear_c18b6((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileSample>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_dc12::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_dc12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_c41a::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CoverageRange___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a0e9a(this: *mut Self) {
        if !__vector_layout_d34d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CoverageRange::__Cr_clear_620c1((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CoverageRange>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d34d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d34d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CoverageRange::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_FunctionCoverage___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_46434(this: *mut Self) {
        if !__vector_layout_178c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_FunctionCoverage::__Cr_clear_245df((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_FunctionCoverage>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_178c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_178c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_FunctionCoverage::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_PositionTickInfo___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_54fcf(this: *mut Self) {
        if !__vector_layout_d105::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_PositionTickInfo::__Cr_clear_ba319((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_PositionTickInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d105::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d105::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_PositionTickInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ProfileNode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e8f0a(this: *mut Self) {
        if !__vector_layout_b73d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ProfileNode::__Cr_clear_e25f2((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ProfileNode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b73d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b73d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ProfileNode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ScriptCoverage___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ecedf(this: *mut Self) {
        if !__vector_layout_8d21::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ScriptCoverage::__Cr_clear_a60e9((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ScriptCoverage>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8d21::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8d21::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ScriptCoverage::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CallArgument___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_760a4(this: *mut Self) {
        if !__vector_layout_9eeb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CallArgument::__Cr_clear_c864c((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CallArgument>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9eeb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9eeb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CallArgument::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_CallFrame___destroy_vector_61fed {
    #[inline]
    pub unsafe fn __Cr_call_b272e(this: *mut Self) {
        if !__vector_layout_5718::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_CallFrame_bff3d::__Cr_clear_7e657((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_2b440>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5718::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5718::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_CallFrame_bff3d::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_EntryPreview___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_177ca(this: *mut Self) {
        if !__vector_layout_b31f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_EntryPreview::__Cr_clear_c092a((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_EntryPreview>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b31f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b31f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_EntryPreview::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_db6f___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_15cad(this: *mut Self) {
        if !__vector_layout_ea59::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_db6f::__Cr_clear_aa540((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_InternalPropertyDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ea59::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ea59::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_db6f::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_0004___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_6bcf6(this: *mut Self) {
        if !__vector_layout_edca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_0004::__Cr_clear_f0cf0((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_PrivatePropertyDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_edca::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_edca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_0004::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_PropertyDescriptor___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cc8e9(this: *mut Self) {
        if !__vector_layout_efbe::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_PropertyDescriptor::__Cr_clear_ded35((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_efbe::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_efbe::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_PropertyDescriptor::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_PropertyPreview___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_aa3b4(this: *mut Self) {
        if !__vector_layout_57db::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_PropertyPreview::__Cr_clear_7ded5((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_PropertyPreview>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_57db::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_57db::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_PropertyPreview::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_RemoteObject___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_16fc7(this: *mut Self) {
        if !__vector_layout_4832::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_RemoteObject::__Cr_clear_6738d((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_RemoteObject_46b3c>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4832::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4832::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_RemoteObject::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_Domain___destroy_vector_66e7a {
    #[inline]
    pub unsafe fn __Cr_call_9e260(this: *mut Self) {
        if !__vector_layout_ad87::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_Domain_6497c::__Cr_clear_db5f5((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_c2cac>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ad87::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ad87::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_Domain_6497c::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_Domain___destroy_vector_15dd2 {
    #[inline]
    pub unsafe fn __Cr_call_4ddbb(this: *mut Self) {
        if !__vector_layout_9458::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_unique_ptr_Domain_d7375::__Cr_clear_3e298((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_886c1>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9458::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9458::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_unique_ptr_Domain_d7375::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Value___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_24356(this: *mut Self) {
        if !__vector_layout_unique_ptr_Value_85ba::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Value::__Cr_clear_99736((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Value>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Value_85ba::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Value_85ba::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Value::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_6a07___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_da443(this: *mut Self) {
        if !__vector_layout_be8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_6a07::__Cr_clear_76f8c((*this).__vec_);
            allocator_traits::<allocator<unordered_map_9342>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_be8e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_be8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_6a07::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_Part___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0054d(this: *mut Self) {
        if !__vector_layout_vector_Part_a95a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_Part::__Cr_clear_ee5d1((*this).__vec_);
            allocator_traits::<allocator<vector_Part>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_Part_a95a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_Part_a95a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_Part::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_weak_ptr_NativeModule___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b0575(this: *mut Self) {
        if !__vector_layout_4244::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_weak_ptr_NativeModule::__Cr_clear_5ffae((*this).__vec_);
            allocator_traits_allocator_weak_ptr_NativeModule::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4244::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4244::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_weak_ptr_NativeModule::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_usize_StrongRootAllocator_usize___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c655b(this: *mut Self) {
        if !__Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::clear((*this).__vec_);
            allocator_traits::<StrongRootAllocator_usize>::deallocate_StrongRootAllocator_usize_ref(
                __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CompiledWasmModule___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_38bb5(this: *mut Self) {
        if !__vector_layout_0198::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CompiledWasmModule::__Cr_clear_aa94f((*this).__vec_);
            allocator_traits::<allocator<CompiledWasmModule>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0198::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0198::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CompiledWasmModule::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CpuProfileDeoptInfo___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7f223(this: *mut Self) {
        if !__vector_layout_8254::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CpuProfileDeoptInfo::__Cr_clear_7226b((*this).__vec_);
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8254::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8254::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CpuProfileDeoptInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SmallVector_OpIndex_2___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_faa65(this: *mut Self) {
        if !__vector_layout_baca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SmallVector_OpIndex_2::__Cr_clear_664b5((*this).__vec_);
            allocator_traits::<allocator_SmallVector_OpIndex_2>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_baca::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_baca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SmallVector_OpIndex_2::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_UniqueArray_i8___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5da84(this: *mut Self) {
        if !__vector_layout_UniqueArray_i8_783f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_UniqueArray_i8::__Cr_clear_e4b17((*this).__vec_);
            allocator_traits_allocator_UniqueArray_i8::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_UniqueArray_i8_783f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_UniqueArray_i8_783f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_UniqueArray_i8::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Part___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_60a06(this: *mut Self) {
        if !__vector_layout_Part_allocator_Part::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Part::__Cr_clear_01777((*this).__vec_);
            allocator_traits::<allocator<Part>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Part_allocator_Part::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Part_allocator_Part::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Part::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PatternData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3001c(this: *mut Self) {
        if !__vector_layout_PatternData_a42f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PatternData::__Cr_clear_a0875((*this).__vec_);
            allocator_traits::<allocator<PatternData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PatternData_a42f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PatternData_a42f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PatternData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PatternItem___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_811f0(this: *mut Self) {
        if !__vector_layout_PatternItem_e832::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PatternItem::__Cr_clear_bbf05((*this).__vec_);
            allocator_traits::<allocator<PatternItem>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PatternItem_e832::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PatternItem_e832::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PatternItem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PatternMap___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_8d84a(this: *mut Self) {
        if !__vector_layout_PatternMap_allocator_PatternMap::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_PatternMap::__Cr_clear_a9f97((*this).__vec_);
            allocator_traits::<allocator<PatternMap>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PatternMap_allocator_PatternMap::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PatternMap_allocator_PatternMap::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PatternMap::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CodeCommentEntry___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ee188(this: *mut Self) {
        if !__vector_layout_CodeCommentEntry_ca72::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CodeCommentEntry::__Cr_clear_0abaf((*this).__vec_);
            allocator_traits::<allocator<CodeCommentEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_CodeCommentEntry_ca72::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CodeCommentEntry_ca72::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CodeCommentEntry::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ContextWorklistPair___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a273d(this: *mut Self) {
        if !__vector_layout_b829::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ContextWorklistPair::__Cr_clear_2542e((*this).__vec_);
            allocator_traits::<allocator<ContextWorklistPair>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b829::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b829::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ContextWorklistPair::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CoverageFunction___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_26d6c(this: *mut Self) {
        if !__vector_layout_CoverageFunction_b168::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CoverageFunction::__Cr_clear_e1b21((*this).__vec_);
            allocator_traits::<allocator<CoverageFunction>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_CoverageFunction_b168::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CoverageFunction_b168::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CoverageFunction::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CoverageScript___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_80241(this: *mut Self) {
        if !__vector_layout_CoverageScript_bc35::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CoverageScript::__Cr_clear_f34ae((*this).__vec_);
            allocator_traits::<allocator<CoverageScript>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_CoverageScript_bc35::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CoverageScript_bc35::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CoverageScript::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ContextChainElement___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ac3f1(this: *mut Self) {
        if !__vector_layout_f9b4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ContextChainElement::__Cr_clear_e2912((*this).__vec_);
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::__Cr_deallocate_T_T_usize_3a201(__vector_layout_f9b4::__alloc(&raw mut (*(*this).__vec_).__layout_), __vector_layout_f9b4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), vector_ContextChainElement::capacity((*this).__vec_));
        }
    }
}

impl DeferredFinalizationJobDataList___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_62caa(this: *mut Self) {
        if !__vector_layout_e55f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            DeferredFinalizationJobDataList::__Cr_clear_366f0((*this).__vec_);
            allocator_traits::<allocator<DeferredFinalizationJobData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e55f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e55f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                DeferredFinalizationJobDataList::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PooledVirtualMemory___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_488a6(this: *mut Self) {
        if !__vector_layout_8573::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PooledVirtualMemory::__Cr_clear_57f53((*this).__vec_);
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8573::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8573::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PooledVirtualMemory::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PerClientSafepointData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c8ccb(this: *mut Self) {
        if !__vector_layout_21a0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PerClientSafepointData::__Cr_clear_c7b91((*this).__vec_);
            allocator_traits::<allocator<PerClientSafepointData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_21a0::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_21a0::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PerClientSafepointData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PooledPage___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cb7fc(this: *mut Self) {
        if !__vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_PooledPage::__Cr_clear_d453a((*this).__vec_);
            allocator_traits::<allocator<PooledPage>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PooledPage::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Chunk___destroy_vector_0045f {
    #[inline]
    pub unsafe fn __Cr_call_d22df(this: *mut Self) {
        if !__Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Chunk_c13ac::__Cr_clear_3efa5((*this).__vec_);
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Chunk_c13ac::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_VirtualMemory___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7edd5(this: *mut Self) {
        if !__vector_layout_VirtualMemory_62da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_VirtualMemory::__Cr_clear_adbde((*this).__vec_);
            allocator_traits::<allocator<VirtualMemory>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_VirtualMemory_62da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_VirtualMemory_62da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_VirtualMemory::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_LoopUsedNodes___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_86d6b(this: *mut Self) {
        if !__vector_layout_LoopUsedNodes_b945::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_LoopUsedNodes::__Cr_clear_b9480((*this).__vec_);
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_LoopUsedNodes_b945::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_LoopUsedNodes::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EntryBuilder___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_186a0(this: *mut Self) {
        if !__vector_layout_EntryBuilder_891b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EntryBuilder::__Cr_clear_112ba((*this).__vec_);
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_EntryBuilder_891b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EntryBuilder_891b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EntryBuilder::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_WeakScriptHandle___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1e24a(this: *mut Self) {
        if !__vector_layout_WeakScriptHandle_006c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_WeakScriptHandle::__Cr_clear_58da7((*this).__vec_);
            allocator_traits::<allocator<WeakScriptHandle>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_WeakScriptHandle_006c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_WeakScriptHandle_006c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_WeakScriptHandle::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_NameMap___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_079f6(this: *mut Self) {
        if !__vector_layout_NameMap_allocator_NameMap::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_NameMap::__Cr_clear_0be29((*this).__vec_);
            allocator_traits_allocator_NameMap::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_NameMap_allocator_NameMap::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_NameMap_allocator_NameMap::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_NameMap::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CachedDebuggingCode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0497a(this: *mut Self) {
        if !__vector_layout_8b47::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CachedDebuggingCode::__Cr_clear_ba992((*this).__vec_);
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8b47::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8b47::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CachedDebuggingCode::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Entry___destroy_vector_05907 {
    #[inline]
    pub unsafe fn __Cr_call_0bef9(this: *mut Self) {
        if !__Cr___vector_layout_Entry_allocator_Entry_94db6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Entry_37bb5::__Cr_clear_b0408((*this).__vec_);
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Entry_allocator_Entry_94db6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Entry_37bb5::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DeserializationUnit___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_dd12e(this: *mut Self) {
        if !__vector_layout_a831::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DeserializationUnit::__Cr_clear_10571((*this).__vec_);
            allocator_traits::<allocator<DeserializationUnit>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a831::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a831::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DeserializationUnit::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_UnpublishedWasmCode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2a411(this: *mut Self) {
        if !__vector_layout_0e0f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_UnpublishedWasmCode::__Cr_clear_a10cc((*this).__vec_);
            allocator_traits::<allocator<UnpublishedWasmCode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0e0f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0e0f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_UnpublishedWasmCode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_WasmCompilationResult___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2cd2a(this: *mut Self) {
        if !__vector_layout_a394::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_WasmCompilationResult::__Cr_clear_856c4((*this).__vec_);
            allocator_traits::<allocator<WasmCompilationResult>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a394::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a394::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_WasmCompilationResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DelayedEntry___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_20957(this: *mut Self) {
        if !__vector_layout_DelayedEntry_d287::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DelayedEntry::__Cr_clear_b3397((*this).__vec_);
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_DelayedEntry_d287::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_DelayedEntry_d287::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DelayedEntry::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EntryMirror___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_8f8c3(this: *mut Self) {
        if !__vector_layout_EntryMirror_bd7b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EntryMirror::__Cr_clear_a5fee((*this).__vec_);
            allocator_traits::<allocator<EntryMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_EntryMirror_bd7b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EntryMirror_bd7b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EntryMirror::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DisassemblyChunk___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_485ee(this: *mut Self) {
        if !__vector_layout_DisassemblyChunk_562c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DisassemblyChunk::__Cr_clear_bdaa2((*this).__vec_);
            allocator_traits::<allocator<DisassemblyChunk>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_DisassemblyChunk_562c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_DisassemblyChunk_562c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DisassemblyChunk::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_InternalPropertyMirror___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_539b3(this: *mut Self) {
        if !__vector_layout_102d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_InternalPropertyMirror::__Cr_clear_ae713((*this).__vec_);
            allocator_traits::<allocator<InternalPropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_102d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_102d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_InternalPropertyMirror::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PrivatePropertyMirror___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_52d51(this: *mut Self) {
        if !__vector_layout_6f61::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PrivatePropertyMirror::__Cr_clear_c4a8f((*this).__vec_);
            allocator_traits::<allocator<PrivatePropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6f61::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6f61::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PrivatePropertyMirror::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PropertyMirror___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_74aa1(this: *mut Self) {
        if !__vector_layout_PropertyMirror_6d54::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PropertyMirror::__Cr_clear_43103((*this).__vec_);
            allocator_traits::<allocator<PropertyMirror>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_PropertyMirror_6d54::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_PropertyMirror_6d54::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PropertyMirror::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_String16___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_28bce(this: *mut Self) {
        if !__vector_layout_String16_allocator_String16::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_String16::__Cr_clear_daae3((*this).__vec_);
            allocator_traits::<allocator<String16>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_String16_allocator_String16::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_String16_allocator_String16::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_String16::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ProfileDescriptor___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_490ba(this: *mut Self) {
        if !__vector_layout_b7fc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ProfileDescriptor::__Cr_clear_f4842((*this).__vec_);
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b7fc::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b7fc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ProfileDescriptor::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_StackTraceDebugDetails {
    #[inline]
    pub unsafe fn __Cr_dtor_b87d9(this: *mut Self) {
        vector_StackTraceDebugDetails___destroy_vector::__Cr_call_3bb51(
            &mut vector_StackTraceDebugDetails___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_StackTraceDebugDetails_ref(this: *mut Self, __x: *mut StackTraceDebugDetails) {
        Self::emplace_back_StackTraceDebugDetails(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e05ee(this: *mut Self) {
        Self::__base_destruct_at_end_StackTraceDebugDetails_ptr(
            this,
            __vector_layout_6d66::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_StackTraceDebugDetails_ptr(
        this: *mut Self,
        __new_last: *mut StackTraceDebugDetails,
    ) {
        let mut soon_to_be_end = __vector_layout_6d66::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<StackTraceDebugDetails>>::destroy_StackTraceDebugDetails_0(
                *__vector_layout_6d66::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6d66::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_StackTraceDebugDetails(
        this: *mut Self,
        __args: *mut StackTraceDebugDetails,
    ) -> *mut StackTraceDebugDetails {
        rt::local!(v, __Cr___split_buffer_03b59<StackTraceDebugDetails>);
        __Cr___split_buffer_03b59::<StackTraceDebugDetails>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6d66::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7df4::end(v as *mut __split_buffer_size_layout_7df4);
        allocator_traits::<allocator<StackTraceDebugDetails>>::construct_56ce(
            *__vector_layout_6d66::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7df4::__set_sentinel(v as *mut __split_buffer_size_layout_7df4, end);
        __vector_layout_6d66::__relocate___split_buffer_6482_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_StackTraceDebugDetails(
        this: *mut Self,
        __args: *mut StackTraceDebugDetails,
    ) -> *mut StackTraceDebugDetails {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<StackTraceDebugDetails>>::construct_56ce(
                *__vector_layout_6d66::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6d66::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6d66::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_StackTraceDebugDetails(this, __args);
        }
        __vector_layout_6d66::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PageStatistics {
    #[inline]
    pub unsafe fn __Cr_dtor_c5608(this: *mut Self) {
        vector_PageStatistics___destroy_vector::__Cr_call_6e46e(&mut vector_PageStatistics___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_1221b(this: *mut Self) {
        Self::__base_destruct_at_end_PageStatistics_ptr(
            this,
            __vector_layout_PageStatistics_4102::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PageStatistics_ptr(
        this: *mut Self,
        __new_last: *mut HeapStatistics_PageStatistics,
    ) {
        let mut soon_to_be_end = __vector_layout_PageStatistics_4102::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::destroy_PageStatistics_0(
                *__vector_layout_PageStatistics_4102::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PageStatistics_4102::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_ccce7(this: *mut Self) -> *mut HeapStatistics_PageStatistics {
        rt::local!(v, __Cr___split_buffer_03b59<HeapStatistics_PageStatistics>);
        __Cr___split_buffer_03b59::<HeapStatistics_PageStatistics>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PageStatistics_4102::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3d76::end(v as *mut __split_buffer_size_layout_3d76);
        allocator_traits::<allocator<HeapStatistics_PageStatistics>>::construct_PageStatistics_0(
            *__vector_layout_PageStatistics_4102::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_3d76::__set_sentinel(v as *mut __split_buffer_size_layout_3d76, end);
        __vector_layout_PageStatistics_4102::__relocate___split_buffer_PageStatistics_e20f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_2c1b8(this: *mut Self) -> *mut HeapStatistics_PageStatistics {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::construct_PageStatistics_0(
                *__vector_layout_PageStatistics_4102::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PageStatistics_4102::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_PageStatistics_4102::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_ccce7(this);
        }
        __vector_layout_PageStatistics_4102::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SpaceStatistics {
    #[inline]
    pub unsafe fn __Cr_dtor_778c2(this: *mut Self) {
        vector_SpaceStatistics___destroy_vector::__Cr_call_a2710(&mut vector_SpaceStatistics___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_ce541(this: *mut Self) {
        Self::__base_destruct_at_end_SpaceStatistics_ptr(
            this,
            __vector_layout_SpaceStatistics_cb4d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SpaceStatistics_ptr(
        this: *mut Self,
        __new_last: *mut HeapStatistics_SpaceStatistics,
    ) {
        let mut soon_to_be_end = __vector_layout_SpaceStatistics_cb4d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::destroy_SpaceStatistics_0(
                *__vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SpaceStatistics_cb4d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_d0fee(this: *mut Self) -> *mut HeapStatistics_SpaceStatistics {
        rt::local!(v, __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics>);
        __Cr___split_buffer_03b59::<HeapStatistics_SpaceStatistics>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0e92::end(v as *mut __split_buffer_size_layout_0e92);
        allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::construct_SpaceStatistics_0(
            *__vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_0e92::__set_sentinel(v as *mut __split_buffer_size_layout_0e92, end);
        __vector_layout_SpaceStatistics_cb4d::__relocate___split_buffer_SpaceStatistics_c006_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_c8ef0(this: *mut Self) -> *mut HeapStatistics_SpaceStatistics {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::construct_SpaceStatistics_0(
                *__vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SpaceStatistics_cb4d::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_SpaceStatistics_cb4d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_d0fee(this);
        }
        __vector_layout_SpaceStatistics_cb4d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SweptPageState {
    #[inline]
    pub unsafe fn __Cr_dtor_3cc6b(this: *mut Self) {
        vector_SweptPageState___destroy_vector::__Cr_call_94d38(&mut vector_SweptPageState___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_SweptPageState_ref(this: *mut Self, __x: *mut SweepingState_SweptPageState) {
        Self::emplace_back_SweptPageState(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_03c7a(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<SweepingState_SweptPageState>>::destroy_SweptPageState_0(
            *__vector_layout_SweptPageState_5d72::__alloc(&raw mut (*this).__layout_),
            __vector_layout_SweptPageState_5d72::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_SweptPageState_5d72::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_1c81a(this: *mut Self) {
        Self::__base_destruct_at_end_SweptPageState_ptr(
            this,
            __vector_layout_SweptPageState_5d72::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SweptPageState_ptr(
        this: *mut Self,
        __new_last: *mut SweepingState_SweptPageState,
    ) {
        let mut soon_to_be_end = __vector_layout_SweptPageState_5d72::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<SweepingState_SweptPageState>>::destroy_SweptPageState_0(
                *__vector_layout_SweptPageState_5d72::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SweptPageState_5d72::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_SweptPageState(
        this: *mut Self,
        __args: *mut SweepingState_SweptPageState,
    ) -> *mut SweepingState_SweptPageState {
        rt::local!(v, __Cr___split_buffer_03b59<SweepingState_SweptPageState>);
        __Cr___split_buffer_03b59::<SweepingState_SweptPageState>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SweptPageState_5d72::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_33ce::end(v as *mut __split_buffer_size_layout_33ce);
        allocator_traits::<allocator<SweepingState_SweptPageState>>::construct_SweptPageState_SweptPageState_0(
            *__vector_layout_SweptPageState_5d72::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_33ce::__set_sentinel(v as *mut __split_buffer_size_layout_33ce, end);
        __vector_layout_SweptPageState_5d72::__relocate___split_buffer_SweptPageState_f89f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_SweptPageState(
        this: *mut Self,
        __args: *mut SweepingState_SweptPageState,
    ) -> *mut SweepingState_SweptPageState {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SweepingState_SweptPageState>>::construct_SweptPageState_SweptPageState_0(
                *__vector_layout_SweptPageState_5d72::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SweptPageState_5d72::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_SweptPageState_5d72::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_SweptPageState(this, __args);
        }
        __vector_layout_SweptPageState_5d72::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Local {
    #[inline]
    pub unsafe fn __Cr_dtor_9086b(this: *mut Self) {
        vector_Local___destroy_vector::__Cr_call_58908(&mut vector_Local___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_7fe12(this: *mut Self) {
        Self::__base_destruct_at_end_Local_ptr(
            this,
            __vector_layout_Local_allocator_Local::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Local_ptr(
        this: *mut Self,
        __new_last: *mut Worklist_Local<Tagged_HeapObject, 64>,
    ) {
        let mut soon_to_be_end = __vector_layout_Local_allocator_Local::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_Local>::destroy_Local_0(
                *__vector_layout_Local_allocator_Local::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Local_allocator_Local::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_3d412(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_Local_fcd1);
            __split_buffer_Local_fcd1::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Local_allocator_Local::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Local_allocator_Local::__relocate___split_buffer_Local_fcd1_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_e1fb(
        this: *mut Self,
        __args: *mut Worklist<Tagged_HeapObject, 64>,
    ) -> *mut Worklist_Local<Tagged_HeapObject, 64> {
        rt::local!(v, __split_buffer_Local_fcd1);
        __split_buffer_Local_fcd1::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Local_allocator_Local::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e476::end(v as *mut __split_buffer_size_layout_e476);
        allocator_traits::<allocator_Local>::construct_Local_1eba(
            *__vector_layout_Local_allocator_Local::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e476::__set_sentinel(v as *mut __split_buffer_size_layout_e476, end);
        __vector_layout_Local_allocator_Local::__relocate___split_buffer_Local_fcd1_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_69a8(
        this: *mut Self,
        __args: *mut Worklist<Tagged_HeapObject, 64>,
    ) -> *mut Worklist_Local<Tagged_HeapObject, 64> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Local>::construct_Local_1eba(
                *__vector_layout_Local_allocator_Local::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Local_allocator_Local::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Local_allocator_Local::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_e1fb(this, __args);
        }
        __vector_layout_Local_allocator_Local::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Locale {
    #[inline]
    pub unsafe fn __Cr_dtor_fb9c7(this: *mut Self) {
        vector_Locale___destroy_vector::__Cr_call_802db(&mut vector_Locale___destroy_vector::new(this));
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_Locale_ref(this: *mut Self, __x: *const Locale) {
        Self::emplace_back_Locale_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_8a854(this: *mut Self) {
        Self::__base_destruct_at_end_Locale_ptr(
            this,
            __vector_layout_Locale_allocator_Locale::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Locale_ptr(this: *mut Self, __new_last: *mut Locale) {
        let mut soon_to_be_end = __vector_layout_Locale_allocator_Locale::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Locale>>::destroy_Locale_0(
                *__vector_layout_Locale_allocator_Locale::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Locale_allocator_Locale::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Locale_ref(this: *mut Self, __args: *const Locale) -> *mut Locale {
        rt::local!(v, __Cr___split_buffer_03b59<Locale>);
        __Cr___split_buffer_03b59::<Locale>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Locale_allocator_Locale::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e656::end(v as *mut __split_buffer_size_layout_e656);
        allocator_traits::<allocator<Locale>>::construct_Locale_Locale_ref_0(
            *__vector_layout_Locale_allocator_Locale::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e656::__set_sentinel(v as *mut __split_buffer_size_layout_e656, end);
        __vector_layout_Locale_allocator_Locale::__relocate___split_buffer_Locale_3ef5_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Locale_ref(this: *mut Self, __args: *const Locale) -> *mut Locale {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Locale>>::construct_Locale_Locale_ref_0(
                *__vector_layout_Locale_allocator_Locale::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Locale_allocator_Locale::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Locale_allocator_Locale::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Locale_ref(this, __args);
        }
        __vector_layout_Locale_allocator_Locale::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_UnicodeString {
    #[inline]
    pub unsafe fn __Cr_dtor_60da4(this: *mut Self) {
        vector_UnicodeString___destroy_vector::__Cr_call_b412b(&mut vector_UnicodeString___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_UnicodeString_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_UnicodeString_02e3::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<UnicodeString>,
        >::select_on_container_copy_construction(
            *__vector_layout_UnicodeString_02e3::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_498f(
            this,
            __vector_layout_UnicodeString_02e3::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_UnicodeString_02e3::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_UnicodeString_ref_9754d(this: *mut Self, __x: *const UnicodeString) {
        Self::emplace_back_UnicodeString_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_UnicodeString_ref_f58c9(this: *mut Self, __x: *mut UnicodeString) {
        Self::emplace_back_UnicodeString(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_11151(this: *mut Self) {
        Self::__base_destruct_at_end_UnicodeString_ptr(
            this,
            __vector_layout_UnicodeString_02e3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_498f(
        this: *mut Self,
        __first: *const UnicodeString,
        __last: *const UnicodeString,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_UnicodeString___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_UnicodeString___destroy_vector>(
            &raw mut guard,
            vector_UnicodeString___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_945a(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_UnicodeString___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_UnicodeString_ptr(this: *mut Self, __new_last: *mut UnicodeString) {
        let mut soon_to_be_end = __vector_layout_UnicodeString_02e3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnicodeString>>::destroy_UnicodeString_0(
                *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_UnicodeString_02e3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_945a(
        this: *mut Self,
        __first: *const UnicodeString,
        __last: *const UnicodeString,
        __n: usize,
    ) {
        let mut tx = vector_UnicodeString__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ab65(
            __vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_UnicodeString_ref(
        this: *mut Self,
        __args: *const UnicodeString,
    ) -> *mut UnicodeString {
        rt::local!(v, __Cr___split_buffer_03b59<UnicodeString>);
        __Cr___split_buffer_03b59::<UnicodeString>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4c94::end(v as *mut __split_buffer_size_layout_4c94);
        allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_ac07(
            *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4c94::__set_sentinel(v as *mut __split_buffer_size_layout_4c94, end);
        __vector_layout_UnicodeString_02e3::__relocate___split_buffer_UnicodeString_1a5f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_UnicodeString(
        this: *mut Self,
        __args: *mut UnicodeString,
    ) -> *mut UnicodeString {
        rt::local!(v, __Cr___split_buffer_03b59<UnicodeString>);
        __Cr___split_buffer_03b59::<UnicodeString>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4c94::end(v as *mut __split_buffer_size_layout_4c94);
        allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_UnicodeString_0(
            *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4c94::__set_sentinel(v as *mut __split_buffer_size_layout_4c94, end);
        __vector_layout_UnicodeString_02e3::__relocate___split_buffer_UnicodeString_1a5f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_UnicodeString_ref(this: *mut Self, __args: *const UnicodeString) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_ac07(
                *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_UnicodeString_02e3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_UnicodeString_02e3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_UnicodeString_ref(this, __args);
        }
        __vector_layout_UnicodeString_02e3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_UnicodeString(this: *mut Self, __args: *mut UnicodeString) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_UnicodeString_0(
                *__vector_layout_UnicodeString_02e3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_UnicodeString_02e3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_UnicodeString_02e3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_UnicodeString(this, __args);
        }
        __vector_layout_UnicodeString_02e3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector___state_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_64f38(this: *mut Self) {
        vector___state_i8___destroy_vector::__Cr_call_4ddfd(&mut vector___state_i8___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back___state_i8_ref(this: *mut Self, __x: *mut __state_i8) {
        Self::emplace_back___state_i8(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_3ad5f(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(
            *__vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*this).__layout_),
            __vector_layout___state_i8_allocator___state_i8::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout___state_i8_allocator___state_i8::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_06ed8(this: *mut Self) {
        Self::__base_destruct_at_end___state_i8_ptr(
            this,
            __vector_layout___state_i8_allocator___state_i8::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end___state_i8_ptr(this: *mut Self, __new_last: *mut __state_i8) {
        let mut soon_to_be_end = __vector_layout___state_i8_allocator___state_i8::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(
                *__vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout___state_i8_allocator___state_i8::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path___state_i8(this: *mut Self, __args: *mut __state_i8) -> *mut __state_i8 {
        rt::local!(v, __Cr___split_buffer_03b59<__state_i8>);
        __Cr___split_buffer_03b59::<__state_i8>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f6fb::end(v as *mut __split_buffer_size_layout_f6fb);
        allocator_traits::<allocator<__state_i8>>::construct___state_i8___state_i8_0(
            *__vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f6fb::__set_sentinel(v as *mut __split_buffer_size_layout_f6fb, end);
        __vector_layout___state_i8_allocator___state_i8::__relocate___split_buffer___state_i8_34c1_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back___state_i8(this: *mut Self, __args: *mut __state_i8) -> *mut __state_i8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__state_i8>>::construct___state_i8___state_i8_0(
                *__vector_layout___state_i8_allocator___state_i8::__alloc(&raw mut (*this).__layout_),
                __vector_layout___state_i8_allocator___state_i8::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout___state_i8_allocator___state_i8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path___state_i8(this, __args);
        }
        __vector_layout___state_i8_allocator___state_i8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_i32_String16 {
    #[inline]
    pub unsafe fn __Cr_dtor_63c7e(this: *mut Self) {
        vector_pair_i32_String16___destroy_vector::__Cr_call_7eecd(
            &mut vector_pair_i32_String16___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_pair_i32_String16_ref(this: *mut Self, __x: *mut pair<i32, String16>) {
        Self::emplace_back_pair_i32_String16(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_63bf1(this: *mut Self) {
        Self::__base_destruct_at_end_pair_i32_String16_ptr(
            this,
            __vector_layout_6b70::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_i32_String16_ptr(this: *mut Self, __new_last: *mut pair<i32, String16>) {
        let mut soon_to_be_end = __vector_layout_6b70::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_pair_i32_String16>::__Cr_destroy_T_T_372_e8af5(
                *__vector_layout_6b70::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6b70::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pair_i32_String16(
        this: *mut Self,
        __args: *mut pair<i32, String16>,
    ) -> *mut pair<i32, String16> {
        rt::local!(v, __split_buffer_abb0);
        __split_buffer_abb0::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6b70::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9778::end(v as *mut __split_buffer_size_layout_9778);
        allocator_traits::<allocator_pair_i32_String16>::construct_c538(
            *__vector_layout_6b70::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_9778::__set_sentinel(v as *mut __split_buffer_size_layout_9778, end);
        __vector_layout_6b70::__relocate___split_buffer_abb0_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pair_i32_String16(
        this: *mut Self,
        __args: *mut pair<i32, String16>,
    ) -> *mut pair<i32, String16> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_pair_i32_String16>::construct_c538(
                *__vector_layout_6b70::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6b70::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6b70::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_pair_i32_String16(this, __args);
        }
        __vector_layout_6b70::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_3722 {
    #[inline]
    pub unsafe fn __Cr_dtor_04d41(this: *mut Self) {
        vector_3722___destroy_vector::__Cr_call_b0b2f(&mut vector_3722___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_9775b(this: *mut Self) {
        Self::__base_destruct_at_end_pair_9527_ptr(this, __vector_layout_880d::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_9527_ptr(this: *mut Self, __new_last: *mut pair_9527) {
        let mut soon_to_be_end = __vector_layout_880d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_9527>>::destroy_1cc2(
                *__vector_layout_880d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_880d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_5714(
        this: *mut Self,
        __args: *mut shared_ptr<TaskRunner>,
        __args_2: *mut unique_ptr_LogCodesTask,
    ) -> *mut pair_9527 {
        rt::local!(v, __Cr___split_buffer_03b59<pair_9527>);
        __Cr___split_buffer_03b59::<pair_9527>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_880d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3e0c::end(v as *mut __split_buffer_size_layout_3e0c);
        allocator_traits::<allocator<pair_9527>>::construct_a97a(
            *__vector_layout_880d::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_3e0c::__set_sentinel(v as *mut __split_buffer_size_layout_3e0c, end);
        __vector_layout_880d::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_9527>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_20d2(
        this: *mut Self,
        __args: *mut shared_ptr<TaskRunner>,
        __args_2: *mut unique_ptr_LogCodesTask,
    ) -> *mut pair_9527 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_9527>>::construct_a97a(
                *__vector_layout_880d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_880d::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_880d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_5714(this, __args, __args_2);
        }
        __vector_layout_880d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_98fb {
    #[inline]
    pub unsafe fn __Cr_dtor_82f55(this: *mut Self) {
        vector_98fb___destroy_vector::__Cr_call_20406(&mut vector_98fb___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_a335a(this: *mut Self) {
        Self::__base_destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr(
            this,
            __vector_layout_e24e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_shared_ptr_NativeModule_bool_ptr(
        this: *mut Self,
        __new_last: *mut pair_shared_ptr_NativeModule_bool,
    ) {
        let mut soon_to_be_end = __vector_layout_e24e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::destroy_99b9(
                *__vector_layout_e24e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e24e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_shared_ptr_NativeModule_bool_ref(
        this: *mut Self,
        __args: *mut shared_ptr<NativeModule>,
        __args_2: *mut bool,
    ) -> *mut pair_shared_ptr_NativeModule_bool {
        rt::local!(v, __Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool>);
        __Cr___split_buffer_03b59::<pair_shared_ptr_NativeModule_bool>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e24e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9c90::end(v as *mut __split_buffer_size_layout_9c90);
        allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::construct_d333(
            *__vector_layout_e24e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_9c90::__set_sentinel(v as *mut __split_buffer_size_layout_9c90, end);
        __vector_layout_e24e::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_shared_ptr_NativeModule_bool_ref(
        this: *mut Self,
        __args: *mut shared_ptr<NativeModule>,
        __args_2: *mut bool,
    ) -> *mut pair_shared_ptr_NativeModule_bool {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_shared_ptr_NativeModule_bool>>::construct_d333(
                *__vector_layout_e24e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e24e::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_e24e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_shared_ptr_NativeModule_bool_ref(this, __args, __args_2);
        }
        __vector_layout_e24e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_3d19 {
    #[inline]
    pub unsafe fn __Cr_dtor_90dfd(this: *mut Self) {
        vector_3d19___destroy_vector::__Cr_call_d27f0(&mut vector_3d19___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_3ede(this: *mut Self, __args: *mut pair_span_const_u8_f2cd) {
        let mut tx = vector_3d19__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_construct_T_T_T_361_f184f(
            *__vector_layout_034c::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_bf30(
        this: *mut Self,
        __position: __wrap_iter<*const pair_span_const_u8_f2cd>,
        __x: *mut pair_span_const_u8_f2cd,
    ) -> __wrap_iter<*mut pair_span_const_u8_f2cd> {
        Self::emplace_bfb9(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_3ed2b(this: *mut Self) {
        Self::__base_destruct_at_end_pair_span_const_u8_f2cd_ptr(
            this,
            __vector_layout_034c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_span_const_u8_f2cd_ptr(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_f2cd,
    ) {
        let mut soon_to_be_end = __vector_layout_034c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_span_const_u8_f2cd>>::destroy_1010(
                *__vector_layout_034c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_034c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_pair_span_const_u8_f2cd_ptr(
        this: *mut Self,
        __from_s: *mut pair_span_const_u8_f2cd,
        __from_e: *mut pair_span_const_u8_f2cd,
        __to: *mut pair_span_const_u8_f2cd,
    ) {
        let old_last = __vector_layout_034c::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_3d19__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_construct_T_T_T_361_f184f(
                    *__vector_layout_034c::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_5b5a(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_bfb9(
        this: *mut Self,
        __position: __wrap_iter<*const pair_span_const_u8_f2cd>,
        __args: *mut pair_span_const_u8_f2cd,
    ) -> __wrap_iter<*mut pair_span_const_u8_f2cd> {
        let mut p = __vector_layout_034c::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            pair_span_const_u8_f2cd,
        >(
            __position,
            Self::begin(this),
        ));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_034c::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_3ede(this, __args);
            } else {
                rt::local!(tmp, __temp_value<pair_span_const_u8_f2cd>);
                __temp_value::<pair_span_const_u8_f2cd>::ctor_0724(
                    tmp,
                    __vector_layout_034c::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_pair_span_const_u8_f2cd_ptr(this, p, end, p.add(1));
                pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                    p,
                    __temp_value::<pair_span_const_u8_f2cd>::get(tmp),
                );
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<pair_span_const_u8_f2cd>);
            __Cr___split_buffer_03b59::<pair_span_const_u8_f2cd>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_034c::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_034c::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<pair_span_const_u8_f2cd>::emplace_back_89de(v, __args);
            p = __vector_layout_034c::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<pair_span_const_u8_f2cd>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_5f2f3(this: *mut Self) {
        vector_pair_string_string___destroy_vector::__Cr_call_5de07(
            &mut vector_pair_string_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_pair_string_string_ref_1411f(
        this: *mut Self,
        __x: *mut pair_const_string_const_string,
    ) {
        Self::__Cr_emplace_back_pair_string_string_pair_string_string_ref_1091_091c9(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_114c9(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_pair_string_string_ptr_3cf9f(
            this,
            __vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_13ec(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_pair_string_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_pair_string_string___destroy_vector>(
            &raw mut guard,
            vector_pair_string_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_2e99(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_pair_string_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_pair_string_string_ptr_3cf9f(
        this: *mut Self,
        __new_last: *mut pair_const_string_const_string,
    ) {
        let mut soon_to_be_end = __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_destroy_T_T_372_41fd7(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3c0c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_2e99(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
        __n: usize,
    ) {
        let mut tx = vector_pair_string_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0028(
            __vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_pair_string_string_pair_string_string_ref_1060_125eb(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_7849(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_pair_string_string_pair_string_string_ref_1091_091c9(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_7849(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_pair_string_string_pair_string_string_ref_1060_125eb(this, __args);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_u32_CallTargetVector {
    #[inline]
    pub unsafe fn __Cr_dtor_8c2d2(this: *mut Self) {
        vector_pair_u32_CallTargetVector___destroy_vector::__Cr_call_98654(
            &mut vector_pair_u32_CallTargetVector___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_d4646(this: *mut Self) {
        Self::__base_destruct_at_end_pair_u32_CallTargetVector_ptr(
            this,
            __vector_layout_391c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_u32_CallTargetVector_ptr(
        this: *mut Self,
        __new_last: *mut pair_u32_CallTargetVector,
    ) {
        let mut soon_to_be_end = __vector_layout_391c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::__Cr_destroy_T_T_372_7636b::<u32, CallTarget, 4>(
                *__vector_layout_391c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_391c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_CallTargetVector_ref(
        this: *mut Self,
        __args: u32,
        __args_2: *mut base_SmallVector_fb147<CallTarget, 4>,
    ) -> *mut pair_u32_CallTargetVector {
        rt::local!(v, __Cr___split_buffer_03b59<pair_u32_CallTargetVector>);
        __Cr___split_buffer_03b59::<pair_u32_CallTargetVector>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_391c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ddd7::end(v as *mut __split_buffer_size_layout_ddd7);
        allocator_traits::<allocator<pair_u32_CallTargetVector>>::construct_8c0b(
            *__vector_layout_391c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_ddd7::__set_sentinel(v as *mut __split_buffer_size_layout_ddd7, end);
        __vector_layout_391c::__relocate___split_buffer_26ba_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_CallTargetVector_ref(
        this: *mut Self,
        __args: u32,
        __args_2: *mut base_SmallVector_fb147<CallTarget, 4>,
    ) -> *mut pair_u32_CallTargetVector {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::construct_8c0b(
                *__vector_layout_391c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_391c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_391c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_CallTargetVector_ref(this, __args, __args_2);
        }
        __vector_layout_391c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_Global_Context_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_a8fef(this: *mut Self) {
        vector_pair_Global_Context_const_i8_ptr___destroy_vector::__Cr_call_e6713(
            &mut vector_pair_Global_Context_const_i8_ptr___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_81d1c(this: *mut Self) {
        Self::__base_destruct_at_end_pair_Global_Context_const_i8_ptr_ptr(
            this,
            __vector_layout_c4ec::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_Global_Context_const_i8_ptr_ptr(
        this: *mut Self,
        __new_last: *mut pair_Global_Context_const_i8_ptr,
    ) {
        let mut soon_to_be_end = __vector_layout_c4ec::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::destroy_f992(
                *__vector_layout_c4ec::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_c4ec::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Global_Context_i8_ptr_ref(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut pair_Global_Context_const_i8_ptr {
        rt::local!(v, __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr>);
        __Cr___split_buffer_03b59::<pair_Global_Context_const_i8_ptr>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_c4ec::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cd2b::end(v as *mut __split_buffer_size_layout_cd2b);
        allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::construct_c241(
            *__vector_layout_c4ec::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_cd2b::__set_sentinel(v as *mut __split_buffer_size_layout_cd2b, end);
        __vector_layout_c4ec::__relocate___split_buffer_dac6_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Global_Context_i8_ptr_ref(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut pair_Global_Context_const_i8_ptr {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::construct_c241(
                *__vector_layout_c4ec::__alloc(&raw mut (*this).__layout_),
                __vector_layout_c4ec::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_c4ec::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Global_Context_i8_ptr_ref(this, __args, __args_2);
        }
        __vector_layout_c4ec::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_b469 {
    #[inline]
    pub unsafe fn __Cr_dtor_a9731(this: *mut Self) {
        vector_b469___destroy_vector::__Cr_call_aba7f(&mut vector_b469___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_pair_String16_5977_ref(
        this: *mut Self,
        __x: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) {
        Self::emplace_back_c58b(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_37fc7(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator_772a>::destroy_7ecc(
            *__vector_layout_5424::__alloc(&raw mut (*this).__layout_),
            __vector_layout_5424::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_5424::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_19507(this: *mut Self) {
        Self::__base_destruct_at_end_pair_String16_5977_ptr(
            this,
            __vector_layout_5424::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_String16_5977_ptr(
        this: *mut Self,
        __new_last: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) {
        let mut soon_to_be_end = __vector_layout_5424::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_772a>::destroy_7ecc(
                *__vector_layout_5424::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5424::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_b39d(
        this: *mut Self,
        __args: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) -> *mut pair<String16, unique_ptr_DictionaryValue> {
        rt::local!(v, __split_buffer_42a7);
        __split_buffer_42a7::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5424::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4203::end(v as *mut __split_buffer_size_layout_4203);
        allocator_traits::<allocator_772a>::construct_8bf6(
            *__vector_layout_5424::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4203::__set_sentinel(v as *mut __split_buffer_size_layout_4203, end);
        __vector_layout_5424::__relocate___split_buffer_42a7_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_c58b(
        this: *mut Self,
        __args: *mut pair<String16, unique_ptr_DictionaryValue>,
    ) -> *mut pair<String16, unique_ptr_DictionaryValue> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_772a>::construct_8bf6(
                *__vector_layout_5424::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5424::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5424::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_b39d(this, __args);
        }
        __vector_layout_5424::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_dtor_617c0(this: *mut Self) {
        vector_string___destroy_vector::__Cr_call_b9792(&mut vector_string___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_string_ref_80f08(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_string_allocator_string::__Cr_new_T_3ed6f(
            allocator_traits_allocator_string::select_on_container_copy_construction(
                *__vector_layout_string_allocator_string::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_string_ptr_778a(
            this,
            __vector_layout_string_allocator_string::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_string_allocator_string::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_a6bf0(this: *mut Self, __il: initializer_list<basic_string<i8>>) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        Self::__init_with_size_const_string_ptr_778a(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn op_assign_initializer_list_string(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
    ) -> *mut Self {
        Self::__Cr_assign_const_string_ptr_0_string_ptr_string_ptr_319_0d4fe(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_string_ref_03688(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_vector_string_ref_true_type_372ac(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_assign_const_string_ptr_0_string_ptr_string_ptr_319_0d4fe(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        Self::__assign_with_size_93d5(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<basic_string<i8>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_string_ref_ccded(this: *mut Self, __x: *const basic_string<i8>) {
        Self::__Cr_emplace_back_string_ref_string_ref_1091_d1261(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_string_ref_206d1(this: *mut Self, __x: *mut basic_string<i8>) {
        Self::__Cr_emplace_back_string_string_ref_1091_fd5af(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_1091c(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_string_ptr_404b6(
            this,
            __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_const_string_ptr_778a(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_string_ptr_d138(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_fe9bd(this: *mut Self, __new_last: *mut basic_string<i8>) {
        Self::__Cr___base_destruct_at_end_string_ptr_404b6(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_string_ptr_404b6(this: *mut Self, __new_last: *mut basic_string<i8>) {
        let mut soon_to_be_end = __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_string::destroy_string_ptr(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_string_allocator_string::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_4ae4b(this: *mut Self) {
        if !__vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_1091c(this);
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_string_allocator_string::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_023f0(this: *mut Self, __n: usize) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const basic_string<i8> != new_end {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_string_ptr_d138(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_8b3b(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_24f5(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_5bc5(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_eb2a(
        this: *mut Self,
        __first: __wrap_iter_const_string_view_ptr,
        __last: __wrap_iter_const_string_view_ptr,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_fb62(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_vector_string_ref_true_type_372ac(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_4ae4b(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_string_allocator_string::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_string_ref_aa8bf(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::__Cr_assign_const_string_ptr_0_string_ptr_string_ptr_319_0d4fe(
                this,
                __vector_layout_string_allocator_string::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_string_allocator_string::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_93d5(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_4e0d(
                    __first,
                    size as isize,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_const_string_ptr_d138(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_const_string_ptr_5f27(
                    __first,
                    __last,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__Cr___destruct_at_end_string_ptr_fe9bd(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_4ae4b(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_const_string_ptr_d138(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_ptr_usize_ref(
        this: *mut Self,
        __args: *mut *mut i8,
        __args_2: *mut usize,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_string_i8_ptr_usize_ref_0(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1060_4c078(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut usize,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_string_const_i8_ptr_usize_0(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_ref_string_ref_1060_e226f(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_6129b(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_string_ref_1060_97ff3(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8_ptr_usize_ref(
        this: *mut Self,
        __args: *mut *mut i8,
        __args_2: *mut usize,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_string_i8_ptr_usize_ref_0(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_ptr_usize_ref(this, __args, __args_2);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1091_8ae9f(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut usize,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_string_const_i8_ptr_usize_0(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1060_4c078(
                this, __args, __args_2,
            );
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ref_string_ref_1091_d1261(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_6129b(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_ref_string_ref_1060_e226f(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_1091_fd5af(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_string_ref_1060_97ff3(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_string_ptr___wrap_iter_const_(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<basic_string<i8>>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(__first, __last) {
            Self::__Cr___destruct_at_end_string_ptr_fe9bd(
                this,
                move__string_ptr_string_ptr(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<basic_string<i8>>(__last, __first)),
                    __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr___move_range_string_ptr_string_ptr_string_ptr_af230(
        this: *mut Self,
        __from_s: *mut basic_string<i8>,
        __from_e: *mut basic_string<i8>,
        __to: *mut basic_string<i8>,
    ) {
        let old_last = __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_string_ptr_string_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_6cdf6(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_023f0(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr___construct_at_end_usize_59025(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<basic_string<i8>>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__Cr___destruct_at_end_string_ptr_fe9bd(
                this,
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_thread {
    #[inline]
    pub unsafe fn __Cr_dtor_cbf0e(this: *mut Self) {
        vector_thread___destroy_vector::__Cr_call_4d149(&mut vector_thread___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_77b0d(this: *mut Self) {
        Self::__base_destruct_at_end_thread_ptr(
            this,
            __vector_layout_thread_allocator_thread::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_thread_ptr(this: *mut Self, __new_last: *mut thread) {
        let mut soon_to_be_end = __vector_layout_thread_allocator_thread::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<thread>>::destroy_thread_0(
                *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_thread_allocator_thread::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CustomSpaceBase {
    #[inline]
    pub unsafe fn __Cr_dtor_659fa(this: *mut Self) {
        vector_unique_ptr_CustomSpaceBase___destroy_vector::__Cr_call_162a5(
            &mut vector_unique_ptr_CustomSpaceBase___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_edf0b(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CustomSpaceBase_ptr(
            this,
            __vector_layout_d93b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CustomSpaceBase_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CustomSpaceBase,
    ) {
        let mut soon_to_be_end = __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::destroy_unique_ptr_CustomSpaceBase_0(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d93b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_BaseSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_72fa9(this: *mut Self) {
        vector_unique_ptr_BaseSpace___destroy_vector::__Cr_call_5c797(
            &mut vector_unique_ptr_BaseSpace___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_72309(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_BaseSpace_ptr(
            this,
            __vector_layout_ff46::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_BaseSpace_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BaseSpace,
    ) {
        let mut soon_to_be_end = __vector_layout_ff46::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_BaseSpace>>::destroy_unique_ptr_BaseSpace_0(
                *__vector_layout_ff46::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ff46::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Node {
    #[inline]
    pub unsafe fn __Cr_dtor_716f2(this: *mut Self) {
        vector_unique_ptr_Node___destroy_vector::__Cr_call_65b12(&mut vector_unique_ptr_Node___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_0b3bc(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Node_ptr(
            this,
            __vector_layout_unique_ptr_Node_6575::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Node_ptr(this: *mut Self, __new_last: *mut unique_ptr_Node) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Node_6575::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Node>>::destroy_unique_ptr_Node_0(
                *__vector_layout_unique_ptr_Node_6575::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Node_6575::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Task {
    #[inline]
    pub unsafe fn __Cr_dtor_e2099(this: *mut Self) {
        vector_unique_ptr_Task___destroy_vector::__Cr_call_e0611(&mut vector_unique_ptr_Task___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn op_assign_vector_unique_ptr_Task_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_unique_ptr_Task_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn insert_7b69(
        this: *mut Self,
        __position: __wrap_iter<*const __Cr_unique_ptr_Task_abff1>,
        __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    ) -> __wrap_iter<*mut __Cr_unique_ptr_Task_abff1> {
        Self::__insert_with_size_2585(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_268cb::<__Cr_unique_ptr_Task_abff1>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_b990c(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Task_ptr(
            this,
            __vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_b59e(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __n: isize,
        __position: *mut __Cr_unique_ptr_Task_abff1,
    ) {
        __copy_n_c50d(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Task_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Task_abff1,
    ) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Task_c3c6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::destroy_unique_ptr_Task_0(
                *__vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Task_c3c6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_4beac(this: *mut Self) {
        if !__vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_b990c(this);
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_unique_ptr_Task_c3c6::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_ce8c(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __n: usize,
    ) {
        let mut tx = vector_unique_ptr_Task__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_f3e6(
            __vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_unique_ptr_Task_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_4beac(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_unique_ptr_Task_c3c6::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __move_range_unique_ptr_Task_ptr(
        this: *mut Self,
        __from_s: *mut __Cr_unique_ptr_Task_abff1,
        __from_e: *mut __Cr_unique_ptr_Task_abff1,
        __to: *mut __Cr_unique_ptr_Task_abff1,
    ) {
        let old_last = __vector_layout_unique_ptr_Task_c3c6::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_unique_ptr_Task__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_construct_T_T_T_361_827cb::<Task>(
                    *__vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_95f7(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_2585(
        this: *mut Self,
        __position: __wrap_iter<*const __Cr_unique_ptr_Task_abff1>,
        __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __n: isize,
    ) -> __wrap_iter<*mut __Cr_unique_ptr_Task_abff1> {
        let mut p = __vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<__Cr_unique_ptr_Task_abff1>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_unique_ptr_Task_c3c6::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_unique_ptr_Task_c3c6::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_aeee3::<__Cr_unique_ptr_Task_abff1>(__first, dx);
                    Self::__construct_at_end_ce8c(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_unique_ptr_Task_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_b59e(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_unique_ptr_Task_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_b59e(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1>);
                __Cr___split_buffer_03b59::<__Cr_unique_ptr_Task_abff1>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_unique_ptr_Task_c3c6::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_unique_ptr_Task_c3c6::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<__Cr_unique_ptr_Task_abff1>::__construct_at_end_with_size_3bd0(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_unique_ptr_Task_c3c6::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_ParallelItem {
    #[inline]
    pub unsafe fn __Cr_dtor_9bf87(this: *mut Self) {
        vector_unique_ptr_ParallelItem___destroy_vector::__Cr_call_64959(
            &mut vector_unique_ptr_ParallelItem___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_7d8ff(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ParallelItem_ptr(
            this,
            __vector_layout_4060::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ParallelItem_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ParallelItem,
    ) {
        let mut soon_to_be_end = __vector_layout_4060::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ParallelItem>>::destroy_unique_ptr_ParallelItem_0(
                *__vector_layout_4060::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4060::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_TaskState {
    #[inline]
    pub unsafe fn __Cr_dtor_11022(this: *mut Self) {
        vector_unique_ptr_TaskState___destroy_vector::__Cr_call_f9310(
            &mut vector_unique_ptr_TaskState___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_ae849(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_TaskState_ptr(
            this,
            __vector_layout_cc9d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_TaskState_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TaskState,
    ) {
        let mut soon_to_be_end = __vector_layout_cc9d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_TaskState>>::destroy_unique_ptr_TaskState_0(
                *__vector_layout_cc9d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_cc9d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CpuProfile {
    #[inline]
    pub unsafe fn __Cr_dtor_e0bd6(this: *mut Self) {
        vector_unique_ptr_CpuProfile___destroy_vector::__Cr_call_9e1d1(
            &mut vector_unique_ptr_CpuProfile___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_8ba00(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CpuProfile_ptr(
            this,
            __vector_layout_a4d0::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CpuProfile_ptr(this: *mut Self, __new_last: *mut unique_ptr_CpuProfile) {
        Self::__base_destruct_at_end_unique_ptr_CpuProfile_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CpuProfile_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CpuProfile,
    ) {
        let mut soon_to_be_end = __vector_layout_a4d0::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CpuProfile>>::destroy_unique_ptr_CpuProfile_0(
                *__vector_layout_a4d0::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a4d0::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_unique_ptr_CpuProfile_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr_CpuProfile>,
    ) -> __wrap_iter<*mut unique_ptr_CpuProfile> {
        rt::check!(!op_eq_194::<unique_ptr_CpuProfile>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<unique_ptr_CpuProfile>(__position, Self::cbegin(this));
        let p = __vector_layout_a4d0::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_unique_ptr_CpuProfile_ptr(
            this,
            move__75ca(p.add(1), __vector_layout_a4d0::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_Evacuator {
    #[inline]
    pub unsafe fn __Cr_dtor_801aa(this: *mut Self) {
        vector_unique_ptr_Evacuator___destroy_vector::__Cr_call_cc564(
            &mut vector_unique_ptr_Evacuator___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_36423(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Evacuator_ptr(
            this,
            __vector_layout_6dcf::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Evacuator_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Evacuator,
    ) {
        let mut soon_to_be_end = __vector_layout_6dcf::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Evacuator>>::destroy_unique_ptr_Evacuator_0(
                *__vector_layout_6dcf::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6dcf::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_HeapSnapshot {
    #[inline]
    pub unsafe fn __Cr_dtor_dd487(this: *mut Self) {
        vector_unique_ptr_HeapSnapshot___destroy_vector::__Cr_call_6ec42(
            &mut vector_unique_ptr_HeapSnapshot___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b08e8(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_HeapSnapshot_ptr(
            this,
            __vector_layout_bb1f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_HeapSnapshot_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_HeapSnapshot,
    ) {
        Self::__base_destruct_at_end_unique_ptr_HeapSnapshot_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_HeapSnapshot_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_HeapSnapshot,
    ) {
        let mut soon_to_be_end = __vector_layout_bb1f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_HeapSnapshot>>::destroy_unique_ptr_HeapSnapshot_0(
                *__vector_layout_bb1f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_bb1f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_9143(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr_HeapSnapshot>,
    ) -> __wrap_iter<*mut unique_ptr_HeapSnapshot> {
        rt::check!(!op_eq_194::<unique_ptr_HeapSnapshot>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<unique_ptr_HeapSnapshot>(__position, Self::cbegin(this));
        let p = __vector_layout_bb1f::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_unique_ptr_HeapSnapshot_ptr(
            this,
            move__824c(p.add(1), __vector_layout_bb1f::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_Scavenger {
    #[inline]
    pub unsafe fn __Cr_dtor_fe1fe(this: *mut Self) {
        vector_unique_ptr_Scavenger___destroy_vector::__Cr_call_75b04(
            &mut vector_unique_ptr_Scavenger___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_a7826(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Scavenger_ptr(
            this,
            __vector_layout_0b6c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Scavenger_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Scavenger,
    ) {
        let mut soon_to_be_end = __vector_layout_0b6c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Scavenger>>::destroy_unique_ptr_Scavenger_0(
                *__vector_layout_0b6c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0b6c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_BlockVector {
    #[inline]
    pub unsafe fn __Cr_dtor_0aa35(this: *mut Self) {
        vector_unique_ptr_BlockVector___destroy_vector::__Cr_call_a68a0(
            &mut vector_unique_ptr_BlockVector___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_392fa(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_BlockVector_ptr(
            this,
            __vector_layout_15cb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_BlockVector_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BlockVector,
    ) {
        let mut soon_to_be_end = __vector_layout_15cb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_BlockVector>>::destroy_unique_ptr_BlockVector_0(
                *__vector_layout_15cb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_15cb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_d191 {
    #[inline]
    pub unsafe fn __Cr_dtor_f84ef(this: *mut Self) {
        vector_d191___destroy_vector::__Cr_call_d838e(&mut vector_d191___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e7778(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr(
            this,
            __vector_layout_8ac0::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_TurbofanCompilationJob_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TurbofanCompilationJob,
    ) {
        let mut soon_to_be_end = __vector_layout_8ac0::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::destroy_366a(
                *__vector_layout_8ac0::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8ac0::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_UpdatingItem {
    #[inline]
    pub unsafe fn __Cr_dtor_944fd(this: *mut Self) {
        vector_unique_ptr_UpdatingItem___destroy_vector::__Cr_call_4f7b5(
            &mut vector_unique_ptr_UpdatingItem___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_6f26e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_UpdatingItem_ptr(
            this,
            __vector_layout_d445::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_UpdatingItem_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_UpdatingItem,
    ) {
        let mut soon_to_be_end = __vector_layout_d445::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_UpdatingItem>>::destroy_unique_ptr_UpdatingItem_0(
                *__vector_layout_d445::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d445::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_78e3(
        this: *mut Self,
        __args: *mut unique_ptr_RememberedSetUpdatingItem,
    ) -> *mut unique_ptr_UpdatingItem {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_UpdatingItem>);
        __Cr___split_buffer_03b59::<unique_ptr_UpdatingItem>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d445::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_24d9::end(v as *mut __split_buffer_size_layout_24d9);
        allocator_traits::<allocator<unique_ptr_UpdatingItem>>::construct_05a8(
            *__vector_layout_d445::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_24d9::__set_sentinel(v as *mut __split_buffer_size_layout_24d9, end);
        __vector_layout_d445::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_UpdatingItem>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_b48a(
        this: *mut Self,
        __args: *mut unique_ptr_RememberedSetUpdatingItem,
    ) -> *mut unique_ptr_UpdatingItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_UpdatingItem>>::construct_05a8(
                *__vector_layout_d445::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d445::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d445::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_78e3(this, __args);
        }
        __vector_layout_d445::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_QueueImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_bc38c(this: *mut Self) {
        vector_unique_ptr_QueueImpl___destroy_vector::__Cr_call_06336(
            &mut vector_unique_ptr_QueueImpl___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_11c7d(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_QueueImpl_ptr(
            this,
            __vector_layout_1f9d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_QueueImpl_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_QueueImpl,
    ) {
        let mut soon_to_be_end = __vector_layout_1f9d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_QueueImpl>>::destroy_unique_ptr_QueueImpl_0(
                *__vector_layout_1f9d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1f9d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_AsyncCompileJob {
    #[inline]
    pub unsafe fn __Cr_dtor_b327c(this: *mut Self) {
        vector_unique_ptr_AsyncCompileJob___destroy_vector::__Cr_call_582da(
            &mut vector_unique_ptr_AsyncCompileJob___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_1421c(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_AsyncCompileJob_ptr(
            this,
            __vector_layout_92cf::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_AsyncCompileJob_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_AsyncCompileJob,
    ) {
        let mut soon_to_be_end = __vector_layout_92cf::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_AsyncCompileJob>>::destroy_unique_ptr_AsyncCompileJob_0(
                *__vector_layout_92cf::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_92cf::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_f59a {
    #[inline]
    pub unsafe fn __Cr_dtor_f61cd(this: *mut Self) {
        vector_f59a___destroy_vector::__Cr_call_724b7(&mut vector_f59a___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_8463a(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
            this,
            __vector_layout_ab1f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CompilationEventCallback,
    ) {
        Self::__base_destruct_at_end_unique_ptr_CompilationEventCallback_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CompilationEventCallback,
    ) {
        let mut soon_to_be_end = __vector_layout_ab1f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CompilationEventCallback>>::destroy_b1dc(
                *__vector_layout_ab1f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ab1f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_43c2(
        this: *mut Self,
        __first: __wrap_iter<*const unique_ptr_CompilationEventCallback>,
        __last: __wrap_iter<*const unique_ptr_CompilationEventCallback>,
    ) -> __wrap_iter<*mut unique_ptr_CompilationEventCallback> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<unique_ptr_CompilationEventCallback>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_ab1f::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            unique_ptr_CompilationEventCallback,
        >(
            __first, Self::begin(this)
        ));
        if !__Cr_op_eq_T_T_1f82b::<unique_ptr_CompilationEventCallback>(__first, __last) {
            Self::__destruct_at_end_unique_ptr_CompilationEventCallback_ptr(
                this,
                move__211a(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<unique_ptr_CompilationEventCallback>(__last, __first)),
                    __vector_layout_ab1f::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_StackMemory {
    #[inline]
    pub unsafe fn __Cr_dtor_f2926(this: *mut Self) {
        vector_unique_ptr_StackMemory___destroy_vector::__Cr_call_8cf22(
            &mut vector_unique_ptr_StackMemory___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_40ba4(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<unique_ptr_StackMemory>>::destroy_unique_ptr_StackMemory_0(
            *__vector_layout_884b::__alloc(&raw mut (*this).__layout_),
            __vector_layout_884b::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_884b::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a2482(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_StackMemory_ptr(
            this,
            __vector_layout_884b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_StackMemory_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_StackMemory,
    ) {
        let mut soon_to_be_end = __vector_layout_884b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_StackMemory>>::destroy_unique_ptr_StackMemory_0(
                *__vector_layout_884b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_884b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn __Cr_dtor_67d3a(this: *mut Self) {
        vector_unique_ptr_WasmCode___destroy_vector::__Cr_call_75efd(
            &mut vector_unique_ptr_WasmCode___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b7d32(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_WasmCode_ptr(
            this,
            __vector_layout_d986::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_WasmCode_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_WasmCode,
    ) {
        let mut soon_to_be_end = __vector_layout_d986::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_WasmCode>>::destroy_unique_ptr_WasmCode_0(
                *__vector_layout_d986::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d986::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_WorkerThread {
    #[inline]
    pub unsafe fn __Cr_dtor_823b8(this: *mut Self) {
        vector_unique_ptr_WorkerThread___destroy_vector::__Cr_call_9bb39(
            &mut vector_unique_ptr_WorkerThread___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_f7412(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_WorkerThread_ptr(
            this,
            __vector_layout_7742::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_WorkerThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_WorkerThread,
    ) {
        let mut soon_to_be_end = __vector_layout_7742::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_WorkerThread>>::destroy_unique_ptr_WorkerThread_0(
                *__vector_layout_7742::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_7742::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_TraceBufferChunk {
    #[inline]
    pub unsafe fn __Cr_dtor_a86f6(this: *mut Self) {
        vector_unique_ptr_TraceBufferChunk___destroy_vector::__Cr_call_46a13(
            &mut vector_unique_ptr_TraceBufferChunk___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_896c3(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
            this,
            __vector_layout_5d24::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TraceBufferChunk,
    ) {
        Self::__base_destruct_at_end_unique_ptr_TraceBufferChunk_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TraceBufferChunk,
    ) {
        let mut soon_to_be_end = __vector_layout_5d24::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_TraceBufferChunk>>::destroy_unique_ptr_TraceBufferChunk_0(
                *__vector_layout_5d24::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5d24::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_5969e(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_4d281(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk>);
                __Cr___split_buffer_03b59::<unique_ptr_TraceBufferChunk>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_5d24::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<unique_ptr_TraceBufferChunk>::__Cr___construct_at_end_usize_daae1(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_5d24::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_unique_ptr_TraceBufferChunk_ptr(
                this,
                __vector_layout_5d24::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_unique_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn __Cr_dtor_9c5b8(this: *mut Self) {
        vector_unique_ptr_V8DebuggerScript___destroy_vector::__Cr_call_b719c(
            &mut vector_unique_ptr_V8DebuggerScript___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_64633(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_V8DebuggerScript_ptr(
            this,
            __vector_layout_6ef3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_V8DebuggerScript_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_V8DebuggerScript,
    ) {
        let mut soon_to_be_end = __vector_layout_6ef3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_V8DebuggerScript>>::destroy_unique_ptr_V8DebuggerScript_0(
                *__vector_layout_6ef3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6ef3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn __Cr_dtor_fc962(this: *mut Self) {
        vector_unique_ptr_Inspectable___destroy_vector::__Cr_call_0dff1(
            &mut vector_unique_ptr_Inspectable___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_Inspectable(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        let mut tx = vector_unique_ptr_Inspectable__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_construct_T_T_T_361_827cb::<
            V8InspectorSession_Inspectable,
        >(*__vector_layout_072c::__alloc(&raw mut (*this).__layout_), tx.__pos_, __args);
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_unique_ptr_Inspectable_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const __Cr_unique_ptr_Inspectable_231ba>,
        __x: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) -> __wrap_iter<*mut __Cr_unique_ptr_Inspectable_231ba> {
        Self::emplace_unique_ptr_Inspectable(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_da3f7(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Inspectable_ptr(
            this,
            __vector_layout_072c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Inspectable_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        Self::__base_destruct_at_end_unique_ptr_Inspectable_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Inspectable_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        let mut soon_to_be_end = __vector_layout_072c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::destroy_unique_ptr_Inspectable_0(
                *__vector_layout_072c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_072c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_unique_ptr_Inspectable_ptr(
        this: *mut Self,
        __from_s: *mut __Cr_unique_ptr_Inspectable_231ba,
        __from_e: *mut __Cr_unique_ptr_Inspectable_231ba,
        __to: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        let old_last = __vector_layout_072c::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_unique_ptr_Inspectable__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_construct_T_T_T_361_827cb::<
                    V8InspectorSession_Inspectable,
                >(*__vector_layout_072c::__alloc(&raw mut (*this).__layout_), pos, i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_511e(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_unique_ptr_Inspectable(
        this: *mut Self,
        __position: __wrap_iter<*const __Cr_unique_ptr_Inspectable_231ba>,
        __args: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) -> __wrap_iter<*mut __Cr_unique_ptr_Inspectable_231ba> {
        let mut p = __vector_layout_072c::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            __Cr_unique_ptr_Inspectable_231ba,
        >(
            __position,
            Self::begin(this),
        ));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_072c::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_unique_ptr_Inspectable(this, __args);
            } else {
                rt::local!(tmp, __temp_value<__Cr_unique_ptr_Inspectable_231ba>);
                __temp_value::<__Cr_unique_ptr_Inspectable_231ba>::ctor_unique_ptr_Inspectable(
                    tmp,
                    __vector_layout_072c::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_unique_ptr_Inspectable_ptr(this, p, end, p.add(1));
                __Cr_unique_ptr_Inspectable_231ba::op_assign_unique_ptr_Inspectable_ref(
                    p,
                    __temp_value::<__Cr_unique_ptr_Inspectable_231ba>::get(tmp),
                );
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>);
            __Cr___split_buffer_03b59::<__Cr_unique_ptr_Inspectable_231ba>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_072c::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_072c::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<__Cr_unique_ptr_Inspectable_231ba>::emplace_back_unique_ptr_Inspectable(
                v, __args,
            );
            p = __vector_layout_072c::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_2ecf9(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_4d281(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>);
                __Cr___split_buffer_03b59::<__Cr_unique_ptr_Inspectable_231ba>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_072c::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<__Cr_unique_ptr_Inspectable_231ba>::__Cr___construct_at_end_usize_daae1(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_072c::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_unique_ptr_Inspectable_ptr(
                this,
                __vector_layout_072c::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl __Cr_vector_unique_ptr_SearchMatch_93a89 {
    #[inline]
    pub unsafe fn __Cr_dtor_95734(this: *mut Self) {
        __Cr_vector_unique_ptr_SearchMatch___destroy_vector_33a18::__Cr_call_98428(
            &mut __Cr_vector_unique_ptr_SearchMatch___destroy_vector_33a18::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b210e(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_SearchMatch_ptr_269ae(
            this,
            __vector_layout_9820::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_SearchMatch_ptr_269ae(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_25ae3,
    ) {
        let mut soon_to_be_end = __vector_layout_9820::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_25ae3>>::__Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_b4d62(*__vector_layout_9820::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_9820::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn __Cr_dtor_1e16d(this: *mut Self) {
        vector_unique_ptr_BreakLocation___destroy_vector::__Cr_call_f42bd(
            &mut vector_unique_ptr_BreakLocation___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_794ad(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_BreakLocation_ptr(
            this,
            __vector_layout_ee36::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_BreakLocation_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BreakLocation,
    ) {
        let mut soon_to_be_end = __vector_layout_ee36::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_BreakLocation>>::destroy_unique_ptr_BreakLocation_0(
                *__vector_layout_ee36::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ee36::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_unique_ptr_CallFrame_38dbf {
    #[inline]
    pub unsafe fn __Cr_dtor_5fd1a(this: *mut Self) {
        __Cr_vector_unique_ptr_CallFrame___destroy_vector_92983::__Cr_call_8dbc3(
            &mut __Cr_vector_unique_ptr_CallFrame___destroy_vector_92983::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_cf979(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_CallFrame_ptr_d87ff(
            this,
            __vector_layout_fc34::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_CallFrame_ptr_d87ff(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_bd9ae,
    ) {
        let mut soon_to_be_end = __vector_layout_fc34::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_bd9ae>>::__Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_d7c68(*__vector_layout_fc34::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_fc34::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn __Cr_dtor_d1207(this: *mut Self) {
        vector_unique_ptr_DebugSymbols___destroy_vector::__Cr_call_916fc(
            &mut vector_unique_ptr_DebugSymbols___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_d4c4c(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_DebugSymbols_ptr(
            this,
            __vector_layout_cdc7::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_DebugSymbols_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_DebugSymbols,
    ) {
        let mut soon_to_be_end = __vector_layout_cdc7::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_DebugSymbols>>::destroy_unique_ptr_DebugSymbols_0(
                *__vector_layout_cdc7::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_cdc7::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Location {
    #[inline]
    pub unsafe fn __Cr_dtor_0827e(this: *mut Self) {
        vector_unique_ptr_Location___destroy_vector::__Cr_call_73a13(
            &mut vector_unique_ptr_Location___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b8364(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Location_ptr(
            this,
            __vector_layout_c352::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Location_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Location,
    ) {
        let mut soon_to_be_end = __vector_layout_c352::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Location>>::destroy_unique_ptr_Location_0(
                *__vector_layout_c352::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_c352::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn __Cr_dtor_46231(this: *mut Self) {
        vector_unique_ptr_LocationRange___destroy_vector::__Cr_call_ad0cc(
            &mut vector_unique_ptr_LocationRange___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_64e85(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_LocationRange_ptr(
            this,
            __vector_layout_ec5d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_LocationRange_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_LocationRange,
    ) {
        let mut soon_to_be_end = __vector_layout_ec5d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_LocationRange>>::destroy_unique_ptr_LocationRange_0(
                *__vector_layout_ec5d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ec5d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn __Cr_dtor_ff90c(this: *mut Self) {
        vector_unique_ptr_ResolvedBreakpoint___destroy_vector::__Cr_call_e93c6(
            &mut vector_unique_ptr_ResolvedBreakpoint___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_5f945(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr(
            this,
            __vector_layout_e0e9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ResolvedBreakpoint_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ResolvedBreakpoint,
    ) {
        let mut soon_to_be_end = __vector_layout_e0e9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ResolvedBreakpoint>>::destroy_unique_ptr_ResolvedBreakpoint_0(
                *__vector_layout_e0e9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e0e9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Scope {
    #[inline]
    pub unsafe fn __Cr_dtor_3f2a6(this: *mut Self) {
        vector_unique_ptr_Scope___destroy_vector::__Cr_call_32da5(&mut vector_unique_ptr_Scope___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_01da3(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Scope_ptr(
            this,
            __vector_layout_unique_ptr_Scope_e60c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Scope_ptr(this: *mut Self, __new_last: *mut unique_ptr_Scope) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Scope_e60c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Scope>>::destroy_unique_ptr_Scope_0(
                *__vector_layout_unique_ptr_Scope_e60c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Scope_e60c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn __Cr_dtor_4e535(this: *mut Self) {
        vector_unique_ptr_ScriptPosition___destroy_vector::__Cr_call_dd0e2(
            &mut vector_unique_ptr_ScriptPosition___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_1ff0f(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ScriptPosition_ptr(
            this,
            __vector_layout_21dc::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ScriptPosition_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptPosition,
    ) {
        let mut soon_to_be_end = __vector_layout_21dc::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ScriptPosition>>::destroy_unique_ptr_ScriptPosition_0(
                *__vector_layout_21dc::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_21dc::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_unique_ptr_SearchMatch_c7530 {
    #[inline]
    pub unsafe fn __Cr_dtor_22b17(this: *mut Self) {
        __Cr_vector_unique_ptr_SearchMatch___destroy_vector_7f00f::__Cr_call_0c483(
            &mut __Cr_vector_unique_ptr_SearchMatch___destroy_vector_7f00f::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_26f06(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_SearchMatch_ptr_d6aa8(
            this,
            __vector_layout_a5d9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_SearchMatch_ptr_d6aa8(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_SearchMatch_f5056,
    ) {
        let mut soon_to_be_end = __vector_layout_a5d9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_SearchMatch_f5056>>::__Cr_destroy_unique_ptr_SearchMatch_0_allocator_unique_ptr_SearchMatch_ref_unique_ptr_d8591(*__vector_layout_a5d9::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_a5d9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_3a74 {
    #[inline]
    pub unsafe fn __Cr_dtor_7af03(this: *mut Self) {
        vector_3a74___destroy_vector::__Cr_call_2f37e(&mut vector_3a74___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_de2e5(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CollectGarbageCallback_ptr(
            this,
            __vector_layout_8b18::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CollectGarbageCallback_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CollectGarbageCallback,
    ) {
        let mut soon_to_be_end = __vector_layout_8b18::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CollectGarbageCallback>>::destroy_3966(
                *__vector_layout_8b18::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8b18::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_002f {
    #[inline]
    pub unsafe fn __Cr_dtor_bc074(this: *mut Self) {
        vector_002f___destroy_vector::__Cr_call_efea5(&mut vector_002f___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3ec1b(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr(
            this,
            __vector_layout_e031::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SamplingHeapProfileNode_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileNode,
    ) {
        let mut soon_to_be_end = __vector_layout_e031::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileNode>>::destroy_6bf2(
                *__vector_layout_e031::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e031::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_c41a {
    #[inline]
    pub unsafe fn __Cr_dtor_9bca6(this: *mut Self) {
        vector_c41a___destroy_vector::__Cr_call_4072d(&mut vector_c41a___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_c18b6(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr(
            this,
            __vector_layout_dc12::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SamplingHeapProfileSample_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SamplingHeapProfileSample,
    ) {
        let mut soon_to_be_end = __vector_layout_dc12::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SamplingHeapProfileSample>>::destroy_28e3(
                *__vector_layout_dc12::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_dc12::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn __Cr_dtor_53e9e(this: *mut Self) {
        vector_unique_ptr_CoverageRange___destroy_vector::__Cr_call_a0e9a(
            &mut vector_unique_ptr_CoverageRange___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_620c1(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CoverageRange_ptr(
            this,
            __vector_layout_d34d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CoverageRange_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CoverageRange,
    ) {
        let mut soon_to_be_end = __vector_layout_d34d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CoverageRange>>::destroy_unique_ptr_CoverageRange_0(
                *__vector_layout_d34d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d34d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn __Cr_dtor_b9a05(this: *mut Self) {
        vector_unique_ptr_FunctionCoverage___destroy_vector::__Cr_call_46434(
            &mut vector_unique_ptr_FunctionCoverage___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_245df(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_FunctionCoverage_ptr(
            this,
            __vector_layout_178c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_FunctionCoverage_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_FunctionCoverage,
    ) {
        let mut soon_to_be_end = __vector_layout_178c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_FunctionCoverage>>::destroy_unique_ptr_FunctionCoverage_0(
                *__vector_layout_178c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_178c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_ac488(this: *mut Self) {
        vector_unique_ptr_PositionTickInfo___destroy_vector::__Cr_call_54fcf(
            &mut vector_unique_ptr_PositionTickInfo___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_ba319(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_PositionTickInfo_ptr(
            this,
            __vector_layout_d105::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_PositionTickInfo_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PositionTickInfo,
    ) {
        let mut soon_to_be_end = __vector_layout_d105::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_PositionTickInfo>>::destroy_unique_ptr_PositionTickInfo_0(
                *__vector_layout_d105::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d105::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn __Cr_dtor_27b18(this: *mut Self) {
        vector_unique_ptr_ProfileNode___destroy_vector::__Cr_call_e8f0a(
            &mut vector_unique_ptr_ProfileNode___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_e25f2(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ProfileNode_ptr(
            this,
            __vector_layout_b73d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ProfileNode_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ProfileNode,
    ) {
        let mut soon_to_be_end = __vector_layout_b73d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ProfileNode>>::destroy_unique_ptr_ProfileNode_0(
                *__vector_layout_b73d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b73d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn __Cr_dtor_7d8fd(this: *mut Self) {
        vector_unique_ptr_ScriptCoverage___destroy_vector::__Cr_call_ecedf(
            &mut vector_unique_ptr_ScriptCoverage___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_a60e9(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ScriptCoverage_ptr(
            this,
            __vector_layout_8d21::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ScriptCoverage_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ScriptCoverage,
    ) {
        let mut soon_to_be_end = __vector_layout_8d21::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ScriptCoverage>>::destroy_unique_ptr_ScriptCoverage_0(
                *__vector_layout_8d21::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8d21::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn __Cr_dtor_85737(this: *mut Self) {
        vector_unique_ptr_CallArgument___destroy_vector::__Cr_call_760a4(
            &mut vector_unique_ptr_CallArgument___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_c864c(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CallArgument_ptr(
            this,
            __vector_layout_9eeb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CallArgument_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CallArgument,
    ) {
        let mut soon_to_be_end = __vector_layout_9eeb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CallArgument>>::destroy_unique_ptr_CallArgument_0(
                *__vector_layout_9eeb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_9eeb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_unique_ptr_CallFrame_bff3d {
    #[inline]
    pub unsafe fn __Cr_dtor_5e5a3(this: *mut Self) {
        __Cr_vector_unique_ptr_CallFrame___destroy_vector_61fed::__Cr_call_b272e(
            &mut __Cr_vector_unique_ptr_CallFrame___destroy_vector_61fed::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_7e657(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_CallFrame_ptr_f9189(
            this,
            __vector_layout_5718::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_CallFrame_ptr_f9189(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_CallFrame_2b440,
    ) {
        let mut soon_to_be_end = __vector_layout_5718::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_CallFrame_2b440>>::__Cr_destroy_unique_ptr_CallFrame_0_allocator_unique_ptr_CallFrame_ref_unique_ptr_C_02219(*__vector_layout_5718::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_5718::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn __Cr_dtor_1ff82(this: *mut Self) {
        vector_unique_ptr_EntryPreview___destroy_vector::__Cr_call_177ca(
            &mut vector_unique_ptr_EntryPreview___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_c092a(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_EntryPreview_ptr(
            this,
            __vector_layout_b31f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_EntryPreview_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_EntryPreview,
    ) {
        let mut soon_to_be_end = __vector_layout_b31f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_EntryPreview>>::destroy_unique_ptr_EntryPreview_0(
                *__vector_layout_b31f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b31f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_db6f {
    #[inline]
    pub unsafe fn __Cr_dtor_0948b(this: *mut Self) {
        vector_db6f___destroy_vector::__Cr_call_15cad(&mut vector_db6f___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_aa540(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr(
            this,
            __vector_layout_ea59::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_InternalPropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InternalPropertyDescriptor,
    ) {
        let mut soon_to_be_end = __vector_layout_ea59::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_InternalPropertyDescriptor>>::destroy_5eb5(
                *__vector_layout_ea59::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ea59::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_0004 {
    #[inline]
    pub unsafe fn __Cr_dtor_539ce(this: *mut Self) {
        vector_0004___destroy_vector::__Cr_call_6bcf6(&mut vector_0004___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_f0cf0(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr(
            this,
            __vector_layout_edca::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_PrivatePropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PrivatePropertyDescriptor,
    ) {
        let mut soon_to_be_end = __vector_layout_edca::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_PrivatePropertyDescriptor>>::destroy_b520(
                *__vector_layout_edca::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_edca::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_PropertyDescriptor {
    #[inline]
    pub unsafe fn __Cr_dtor_5be8e(this: *mut Self) {
        vector_unique_ptr_PropertyDescriptor___destroy_vector::__Cr_call_cc8e9(
            &mut vector_unique_ptr_PropertyDescriptor___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_ded35(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_PropertyDescriptor_ptr(
            this,
            __vector_layout_efbe::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_PropertyDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_PropertyDescriptor_dfb65,
    ) {
        let mut soon_to_be_end = __vector_layout_efbe::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>>::destroy_unique_ptr_PropertyDescriptor_0(*__vector_layout_efbe::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_efbe::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn __Cr_dtor_22c9c(this: *mut Self) {
        vector_unique_ptr_PropertyPreview___destroy_vector::__Cr_call_aa3b4(
            &mut vector_unique_ptr_PropertyPreview___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_7ded5(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_PropertyPreview_ptr(
            this,
            __vector_layout_57db::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_PropertyPreview_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_PropertyPreview,
    ) {
        let mut soon_to_be_end = __vector_layout_57db::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_PropertyPreview>>::destroy_unique_ptr_PropertyPreview_0(
                *__vector_layout_57db::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_57db::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn __Cr_dtor_329a5(this: *mut Self) {
        vector_unique_ptr_RemoteObject___destroy_vector::__Cr_call_16fc7(
            &mut vector_unique_ptr_RemoteObject___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_6738d(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_RemoteObject_ptr(
            this,
            __vector_layout_4832::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_RemoteObject_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let mut soon_to_be_end = __vector_layout_4832::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_RemoteObject_46b3c>>::destroy_unique_ptr_RemoteObject_0(
                *__vector_layout_4832::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4832::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_unique_ptr_Domain_6497c {
    #[inline]
    pub unsafe fn __Cr_dtor_816a9(this: *mut Self) {
        __Cr_vector_unique_ptr_Domain___destroy_vector_66e7a::__Cr_call_9e260(
            &mut __Cr_vector_unique_ptr_Domain___destroy_vector_66e7a::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_db5f5(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_Domain_ptr_b8b09(
            this,
            __vector_layout_ad87::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_Domain_ptr_b8b09(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_c2cac,
    ) {
        let mut soon_to_be_end = __vector_layout_ad87::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_c2cac>>::__Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_d8f63(*__vector_layout_ad87::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_ad87::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_unique_ptr_Domain_d7375 {
    #[inline]
    pub unsafe fn __Cr_dtor_c4c03(this: *mut Self) {
        __Cr_vector_unique_ptr_Domain___destroy_vector_15dd2::__Cr_call_4ddbb(
            &mut __Cr_vector_unique_ptr_Domain___destroy_vector_15dd2::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_3e298(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_unique_ptr_Domain_ptr_7a47c(
            this,
            __vector_layout_9458::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_unique_ptr_Domain_ptr_7a47c(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Domain_886c1,
    ) {
        let mut soon_to_be_end = __vector_layout_9458::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Domain_886c1>>::__Cr_destroy_unique_ptr_Domain_0_allocator_unique_ptr_Domain_ref_unique_ptr_Doma_7f321(*__vector_layout_9458::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_9458::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_85673(this: *mut Self) {
        vector_unique_ptr_Value___destroy_vector::__Cr_call_24356(&mut vector_unique_ptr_Value___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_99736(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Value_ptr(
            this,
            __vector_layout_unique_ptr_Value_85ba::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Value_ptr(this: *mut Self, __new_last: *mut unique_ptr_Value) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Value_85ba::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Value>>::destroy_unique_ptr_Value_0(
                *__vector_layout_unique_ptr_Value_85ba::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Value_85ba::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_6a07 {
    #[inline]
    pub unsafe fn __Cr_dtor_1dfed(this: *mut Self) {
        vector_6a07___destroy_vector::__Cr_call_da443(&mut vector_6a07___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_76f8c(this: *mut Self) {
        Self::__base_destruct_at_end_unordered_map_9342_ptr(
            this,
            __vector_layout_be8e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unordered_map_9342_ptr(this: *mut Self, __new_last: *mut unordered_map_9342) {
        let mut soon_to_be_end = __vector_layout_be8e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unordered_map_9342>>::destroy_06e1(
                *__vector_layout_be8e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_be8e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_f81a(
        this: *mut Self,
        __args: *mut unordered_map_9342,
    ) -> *mut unordered_map_9342 {
        rt::local!(v, __Cr___split_buffer_03b59<unordered_map_9342>);
        __Cr___split_buffer_03b59::<unordered_map_9342>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_be8e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0989::end(v as *mut __split_buffer_size_layout_0989);
        allocator_traits::<allocator<unordered_map_9342>>::construct_3a20(
            *__vector_layout_be8e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0989::__set_sentinel(v as *mut __split_buffer_size_layout_0989, end);
        __vector_layout_be8e::__relocate___split_buffer_aa7f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_3c8d(this: *mut Self, __args: *mut unordered_map_9342) -> *mut unordered_map_9342 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unordered_map_9342>>::construct_3a20(
                *__vector_layout_be8e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_be8e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_be8e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_f81a(this, __args);
        }
        __vector_layout_be8e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_vector_Part {
    #[inline]
    pub unsafe fn __Cr_dtor_4ac87(this: *mut Self) {
        vector_vector_Part___destroy_vector::__Cr_call_0054d(&mut vector_vector_Part___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_ee5d1(this: *mut Self) {
        Self::__base_destruct_at_end_vector_Part_ptr(
            this,
            __vector_layout_vector_Part_a95a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_Part_ptr(this: *mut Self, __new_last: *mut vector_Part) {
        let mut soon_to_be_end = __vector_layout_vector_Part_a95a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_Part>>::destroy_vector_Part_0(
                *__vector_layout_vector_Part_a95a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_Part_a95a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_dtor_8343c(this: *mut Self) {
        vector_weak_ptr_NativeModule___destroy_vector::__Cr_call_b0575(
            &mut vector_weak_ptr_NativeModule___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_5ffae(this: *mut Self) {
        Self::__base_destruct_at_end_weak_ptr_NativeModule_ptr(
            this,
            __vector_layout_4244::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_weak_ptr_NativeModule_ptr(
        this: *mut Self,
        __new_last: *mut weak_ptr<NativeModule>,
    ) {
        let mut soon_to_be_end = __vector_layout_4244::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_weak_ptr_NativeModule::destroy_weak_ptr_NativeModule_0(
                *__vector_layout_4244::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4244::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_weak_ptr_NativeModule_ref(
        this: *mut Self,
        __args: *mut weak_ptr<NativeModule>,
    ) -> *mut weak_ptr<NativeModule> {
        rt::local!(v, __Cr___split_buffer_03b59<weak_ptr<NativeModule>>);
        __Cr___split_buffer_03b59::<weak_ptr<NativeModule>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4244::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5b47::end(v as *mut __split_buffer_size_layout_5b47);
        allocator_traits_allocator_weak_ptr_NativeModule::construct_d470(
            *__vector_layout_4244::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5b47::__set_sentinel(v as *mut __split_buffer_size_layout_5b47, end);
        __vector_layout_4244::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<weak_ptr<NativeModule>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_weak_ptr_NativeModule_ref(
        this: *mut Self,
        __args: *mut weak_ptr<NativeModule>,
    ) -> *mut weak_ptr<NativeModule> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_weak_ptr_NativeModule::construct_d470(
                *__vector_layout_4244::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4244::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_4244::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_weak_ptr_NativeModule_ref(this, __args);
        }
        __vector_layout_4244::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_CompiledWasmModule {
    #[inline]
    pub unsafe fn __Cr_dtor_710da(this: *mut Self) {
        vector_CompiledWasmModule___destroy_vector::__Cr_call_38bb5(
            &mut vector_CompiledWasmModule___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_CompiledWasmModule_ref(this: *mut Self, __x: *mut CompiledWasmModule) {
        Self::emplace_back_CompiledWasmModule(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_aa94f(this: *mut Self) {
        Self::__base_destruct_at_end_CompiledWasmModule_ptr(
            this,
            __vector_layout_0198::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CompiledWasmModule_ptr(this: *mut Self, __new_last: *mut CompiledWasmModule) {
        let mut soon_to_be_end = __vector_layout_0198::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CompiledWasmModule>>::destroy_CompiledWasmModule_0(
                *__vector_layout_0198::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0198::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CompiledWasmModule(
        this: *mut Self,
        __args: *mut CompiledWasmModule,
    ) -> *mut CompiledWasmModule {
        rt::local!(v, __Cr___split_buffer_03b59<CompiledWasmModule>);
        __Cr___split_buffer_03b59::<CompiledWasmModule>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0198::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f651::end(v as *mut __split_buffer_size_layout_f651);
        allocator_traits::<allocator<CompiledWasmModule>>::construct_d91e(
            *__vector_layout_0198::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f651::__set_sentinel(v as *mut __split_buffer_size_layout_f651, end);
        __vector_layout_0198::__relocate___split_buffer_e5d8_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CompiledWasmModule(
        this: *mut Self,
        __args: *mut CompiledWasmModule,
    ) -> *mut CompiledWasmModule {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CompiledWasmModule>>::construct_d91e(
                *__vector_layout_0198::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0198::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0198::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CompiledWasmModule(this, __args);
        }
        __vector_layout_0198::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_f6df3(this: *mut Self) {
        vector_CpuProfileDeoptInfo___destroy_vector::__Cr_call_7f223(
            &mut vector_CpuProfileDeoptInfo___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_CpuProfileDeoptInfo_ref(this: *mut Self, __x: *mut CpuProfileDeoptInfo) {
        Self::emplace_back_CpuProfileDeoptInfo(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_7226b(this: *mut Self) {
        Self::__base_destruct_at_end_CpuProfileDeoptInfo_ptr(
            this,
            __vector_layout_8254::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CpuProfileDeoptInfo_ptr(
        this: *mut Self,
        __new_last: *mut CpuProfileDeoptInfo,
    ) {
        let mut soon_to_be_end = __vector_layout_8254::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::destroy_CpuProfileDeoptInfo_0(
                *__vector_layout_8254::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8254::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CpuProfileDeoptInfo(
        this: *mut Self,
        __args: *mut CpuProfileDeoptInfo,
    ) -> *mut CpuProfileDeoptInfo {
        rt::local!(v, __Cr___split_buffer_03b59<CpuProfileDeoptInfo>);
        __Cr___split_buffer_03b59::<CpuProfileDeoptInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8254::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2e5a::end(v as *mut __split_buffer_size_layout_2e5a);
        allocator_traits::<allocator<CpuProfileDeoptInfo>>::construct_0efc(
            *__vector_layout_8254::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2e5a::__set_sentinel(v as *mut __split_buffer_size_layout_2e5a, end);
        __vector_layout_8254::__relocate___split_buffer_9379_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CpuProfileDeoptInfo(
        this: *mut Self,
        __args: *mut CpuProfileDeoptInfo,
    ) -> *mut CpuProfileDeoptInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::construct_0efc(
                *__vector_layout_8254::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8254::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_8254::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CpuProfileDeoptInfo(this, __args);
        }
        __vector_layout_8254::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Part {
    #[inline]
    pub unsafe fn __Cr_dtor_dfaf5(this: *mut Self) {
        vector_Part___destroy_vector::__Cr_call_60a06(&mut vector_Part___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Part_ref(this: *mut Self, __x: *mut Part) { Self::emplace_back_Part(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_01777(this: *mut Self) {
        Self::__base_destruct_at_end_Part_ptr(
            this,
            __vector_layout_Part_allocator_Part::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Part_ptr(this: *mut Self, __new_last: *mut Part) {
        let mut soon_to_be_end = __vector_layout_Part_allocator_Part::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Part>>::destroy_Part_0(
                *__vector_layout_Part_allocator_Part::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Part_allocator_Part::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Part(this: *mut Self, __args: *mut Part) -> *mut Part {
        rt::local!(v, __Cr___split_buffer_03b59<Part>);
        __Cr___split_buffer_03b59::<Part>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Part_allocator_Part::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_bd5b_0bd5b::end(v as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b);
        allocator_traits::<allocator<Part>>::construct_Part_Part_0(
            *__vector_layout_Part_allocator_Part::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_bd5b_0bd5b::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
            end,
        );
        __vector_layout_Part_allocator_Part::__relocate___split_buffer_Part_1ed1_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Part(this: *mut Self, __args: *mut Part) -> *mut Part {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Part>>::construct_Part_Part_0(
                *__vector_layout_Part_allocator_Part::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Part_allocator_Part::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Part_allocator_Part::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Part(this, __args);
        }
        __vector_layout_Part_allocator_Part::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PatternData {
    #[inline]
    pub unsafe fn __Cr_dtor_3829c(this: *mut Self) {
        vector_PatternData___destroy_vector::__Cr_call_3001c(&mut vector_PatternData___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_push_back_PatternData_ref_72449(this: *mut Self, __x: *const PatternData) {
        Self::emplace_back_PatternData_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_PatternData_ref_750df(this: *mut Self, __x: *mut PatternData) {
        Self::emplace_back_PatternData(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a0875(this: *mut Self) {
        Self::__base_destruct_at_end_PatternData_ptr(
            this,
            __vector_layout_PatternData_a42f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PatternData_ptr(this: *mut Self, __new_last: *mut PatternData) {
        let mut soon_to_be_end = __vector_layout_PatternData_a42f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternData>>::destroy_PatternData_0(
                *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PatternData_a42f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PatternData_ref(
        this: *mut Self,
        __args: *const PatternData,
    ) -> *mut PatternData {
        rt::local!(v, __Cr___split_buffer_03b59<PatternData>);
        __Cr___split_buffer_03b59::<PatternData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4d16::end(v as *mut __split_buffer_size_layout_4d16);
        allocator_traits::<allocator<PatternData>>::construct_PatternData_PatternData_ref_0(
            *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4d16::__set_sentinel(v as *mut __split_buffer_size_layout_4d16, end);
        __vector_layout_PatternData_a42f::__relocate___split_buffer_PatternData_6b9b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PatternData(this: *mut Self, __args: *mut PatternData) -> *mut PatternData {
        rt::local!(v, __Cr___split_buffer_03b59<PatternData>);
        __Cr___split_buffer_03b59::<PatternData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4d16::end(v as *mut __split_buffer_size_layout_4d16);
        allocator_traits::<allocator<PatternData>>::construct_PatternData_PatternData_0(
            *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4d16::__set_sentinel(v as *mut __split_buffer_size_layout_4d16, end);
        __vector_layout_PatternData_a42f::__relocate___split_buffer_PatternData_6b9b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PatternData_ref(this: *mut Self, __args: *const PatternData) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_PatternData_PatternData_ref_0(
                *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PatternData_a42f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_PatternData_a42f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PatternData_ref(this, __args);
        }
        __vector_layout_PatternData_a42f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_PatternData(this: *mut Self, __args: *mut PatternData) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_PatternData_PatternData_0(
                *__vector_layout_PatternData_a42f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PatternData_a42f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_PatternData_a42f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PatternData(this, __args);
        }
        __vector_layout_PatternData_a42f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PatternItem {
    #[inline]
    pub unsafe fn __Cr_dtor_26fd9(this: *mut Self) {
        vector_PatternItem___destroy_vector::__Cr_call_811f0(&mut vector_PatternItem___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_PatternItem(this: *mut Self, __il: initializer_list<PatternItem>) {
        (*this).__layout_ = __vector_layout_PatternItem_e832::new();
        Self::__init_with_size_5ae5(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn push_back_PatternItem_ref(this: *mut Self, __x: *mut PatternItem) {
        Self::emplace_back_PatternItem(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_bbf05(this: *mut Self) {
        Self::__base_destruct_at_end_PatternItem_ptr(
            this,
            __vector_layout_PatternItem_e832::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_5ae5(
        this: *mut Self,
        __first: *const PatternItem,
        __last: *const PatternItem,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_PatternItem___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_PatternItem___destroy_vector>(
            &raw mut guard,
            vector_PatternItem___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_d382(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_PatternItem___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PatternItem_ptr(this: *mut Self, __new_last: *mut PatternItem) {
        let mut soon_to_be_end = __vector_layout_PatternItem_e832::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternItem>>::destroy_PatternItem_0(
                *__vector_layout_PatternItem_e832::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PatternItem_e832::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_d382(
        this: *mut Self,
        __first: *const PatternItem,
        __last: *const PatternItem,
        __n: usize,
    ) {
        let mut tx = vector_PatternItem__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_55f9(
            __vector_layout_PatternItem_e832::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PatternItem(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        rt::local!(v, __Cr___split_buffer_03b59<PatternItem>);
        __Cr___split_buffer_03b59::<PatternItem>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PatternItem_e832::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a7ff::end(v as *mut __split_buffer_size_layout_a7ff);
        allocator_traits::<allocator<PatternItem>>::construct_PatternItem_PatternItem_0(
            *__vector_layout_PatternItem_e832::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a7ff::__set_sentinel(v as *mut __split_buffer_size_layout_a7ff, end);
        __vector_layout_PatternItem_e832::__relocate___split_buffer_PatternItem_3043_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PatternItem(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternItem>>::construct_PatternItem_PatternItem_0(
                *__vector_layout_PatternItem_e832::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PatternItem_e832::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_PatternItem_e832::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PatternItem(this, __args);
        }
        __vector_layout_PatternItem_e832::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PatternMap {
    #[inline]
    pub unsafe fn __Cr_dtor_a6f2b(this: *mut Self) {
        vector_PatternMap___destroy_vector::__Cr_call_8d84a(&mut vector_PatternMap___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_PatternMap_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_PatternMap_allocator_PatternMap::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<PatternMap>>::select_on_container_copy_construction(
                *__vector_layout_PatternMap_allocator_PatternMap::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_31c9(
            this,
            __vector_layout_PatternMap_allocator_PatternMap::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_PatternMap_allocator_PatternMap::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_PatternMap(this: *mut Self, __il: initializer_list<PatternMap>) {
        (*this).__layout_ = __vector_layout_PatternMap_allocator_PatternMap::new();
        Self::__init_with_size_31c9(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_a9f97(this: *mut Self) {
        Self::__base_destruct_at_end_PatternMap_ptr(
            this,
            __vector_layout_PatternMap_allocator_PatternMap::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_31c9(
        this: *mut Self,
        __first: *const PatternMap,
        __last: *const PatternMap,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_PatternMap___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_PatternMap___destroy_vector>(
            &raw mut guard,
            vector_PatternMap___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_7071(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_PatternMap___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PatternMap_ptr(this: *mut Self, __new_last: *mut PatternMap) {
        let mut soon_to_be_end = __vector_layout_PatternMap_allocator_PatternMap::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternMap>>::destroy_PatternMap_0(
                *__vector_layout_PatternMap_allocator_PatternMap::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PatternMap_allocator_PatternMap::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_7071(
        this: *mut Self,
        __first: *const PatternMap,
        __last: *const PatternMap,
        __n: usize,
    ) {
        let mut tx = vector_PatternMap__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_b896(
            __vector_layout_PatternMap_allocator_PatternMap::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_CodeCommentEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_6ae62(this: *mut Self) {
        vector_CodeCommentEntry___destroy_vector::__Cr_call_ee188(&mut vector_CodeCommentEntry___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_CodeCommentEntry_ref(this: *mut Self, __x: *mut CodeCommentEntry) {
        Self::emplace_back_CodeCommentEntry(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0abaf(this: *mut Self) {
        Self::__base_destruct_at_end_CodeCommentEntry_ptr(
            this,
            __vector_layout_CodeCommentEntry_ca72::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CodeCommentEntry_ptr(this: *mut Self, __new_last: *mut CodeCommentEntry) {
        let mut soon_to_be_end = __vector_layout_CodeCommentEntry_ca72::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CodeCommentEntry>>::destroy_CodeCommentEntry_0(
                *__vector_layout_CodeCommentEntry_ca72::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_CodeCommentEntry_ca72::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CodeCommentEntry(
        this: *mut Self,
        __args: *mut CodeCommentEntry,
    ) -> *mut CodeCommentEntry {
        rt::local!(v, __Cr___split_buffer_03b59<CodeCommentEntry>);
        __Cr___split_buffer_03b59::<CodeCommentEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CodeCommentEntry_ca72::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_afac::end(v as *mut __split_buffer_size_layout_afac);
        allocator_traits::<allocator<CodeCommentEntry>>::construct_CodeCommentEntry_42b9(
            *__vector_layout_CodeCommentEntry_ca72::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_afac::__set_sentinel(v as *mut __split_buffer_size_layout_afac, end);
        __vector_layout_CodeCommentEntry_ca72::__relocate___split_buffer_CodeCommentEntry_2d92_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CodeCommentEntry(
        this: *mut Self,
        __args: *mut CodeCommentEntry,
    ) -> *mut CodeCommentEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CodeCommentEntry>>::construct_CodeCommentEntry_42b9(
                *__vector_layout_CodeCommentEntry_ca72::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CodeCommentEntry_ca72::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_CodeCommentEntry_ca72::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CodeCommentEntry(this, __args);
        }
        __vector_layout_CodeCommentEntry_ca72::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ContextWorklistPair {
    #[inline]
    pub unsafe fn __Cr_dtor_2bc2c(this: *mut Self) {
        vector_ContextWorklistPair___destroy_vector::__Cr_call_a273d(
            &mut vector_ContextWorklistPair___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_ContextWorklistPair_ref(this: *mut Self, __x: *mut ContextWorklistPair) {
        Self::emplace_back_ContextWorklistPair(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_2542e(this: *mut Self) {
        Self::__base_destruct_at_end_ContextWorklistPair_ptr(
            this,
            __vector_layout_b829::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ContextWorklistPair_ptr(
        this: *mut Self,
        __new_last: *mut ContextWorklistPair,
    ) {
        let mut soon_to_be_end = __vector_layout_b829::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ContextWorklistPair>>::destroy_ContextWorklistPair_0(
                *__vector_layout_b829::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b829::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_cfaa1(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<ContextWorklistPair>);
            __Cr___split_buffer_03b59::<ContextWorklistPair>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_b829::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_b829::__relocate___split_buffer_14f6_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ContextWorklistPair(
        this: *mut Self,
        __args: *mut ContextWorklistPair,
    ) -> *mut ContextWorklistPair {
        rt::local!(v, __Cr___split_buffer_03b59<ContextWorklistPair>);
        __Cr___split_buffer_03b59::<ContextWorklistPair>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b829::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_809e::end(v as *mut __split_buffer_size_layout_809e);
        allocator_traits::<allocator<ContextWorklistPair>>::construct_ef01(
            *__vector_layout_b829::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_809e::__set_sentinel(v as *mut __split_buffer_size_layout_809e, end);
        __vector_layout_b829::__relocate___split_buffer_14f6_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ContextWorklistPair(
        this: *mut Self,
        __args: *mut ContextWorklistPair,
    ) -> *mut ContextWorklistPair {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ContextWorklistPair>>::construct_ef01(
                *__vector_layout_b829::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b829::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b829::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ContextWorklistPair(this, __args);
        }
        __vector_layout_b829::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_CoverageFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_02ebe(this: *mut Self) {
        vector_CoverageFunction___destroy_vector::__Cr_call_26d6c(&mut vector_CoverageFunction___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e1b21(this: *mut Self) {
        Self::__base_destruct_at_end_CoverageFunction_ptr(
            this,
            __vector_layout_CoverageFunction_b168::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CoverageFunction_ptr(this: *mut Self, __new_last: *mut CoverageFunction) {
        let mut soon_to_be_end = __vector_layout_CoverageFunction_b168::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CoverageFunction>>::destroy_CoverageFunction_0(
                *__vector_layout_CoverageFunction_b168::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_CoverageFunction_b168::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CoverageFunction_ref(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        rt::local!(v, __Cr___split_buffer_03b59<CoverageFunction>);
        __Cr___split_buffer_03b59::<CoverageFunction>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CoverageFunction_b168::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1c9b::end(v as *mut __split_buffer_size_layout_1c9b);
        allocator_traits::<allocator<CoverageFunction>>::construct_CoverageFunction_9d89(
            *__vector_layout_CoverageFunction_b168::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1c9b::__set_sentinel(v as *mut __split_buffer_size_layout_1c9b, end);
        __vector_layout_CoverageFunction_b168::__relocate___split_buffer_CoverageFunction_e9b9_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CoverageFunction_ref(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageFunction>>::construct_CoverageFunction_9d89(
                *__vector_layout_CoverageFunction_b168::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CoverageFunction_b168::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_CoverageFunction_b168::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CoverageFunction_ref(this, __args);
        }
        __vector_layout_CoverageFunction_b168::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_CoverageScript {
    #[inline]
    pub unsafe fn __Cr_dtor_23266(this: *mut Self) {
        vector_CoverageScript___destroy_vector::__Cr_call_80241(&mut vector_CoverageScript___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_5c2c1(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<CoverageScript>>::destroy_CoverageScript_0(
            *__vector_layout_CoverageScript_bc35::__alloc(&raw mut (*this).__layout_),
            __vector_layout_CoverageScript_bc35::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_CoverageScript_bc35::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f34ae(this: *mut Self) {
        Self::__base_destruct_at_end_CoverageScript_ptr(
            this,
            __vector_layout_CoverageScript_bc35::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CoverageScript_ptr(this: *mut Self, __new_last: *mut CoverageScript) {
        let mut soon_to_be_end = __vector_layout_CoverageScript_bc35::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CoverageScript>>::destroy_CoverageScript_0(
                *__vector_layout_CoverageScript_bc35::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_CoverageScript_bc35::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_ContextChainElement {
    #[inline]
    pub unsafe fn __Cr_dtor_d3600(this: *mut Self) {
        vector_ContextChainElement___destroy_vector::__Cr_call_ac3f1(
            &mut vector_ContextChainElement___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_ContextChainElement_ref(
        this: *mut Self,
        __x: *const DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        Self::emplace_back_ContextChainElement_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e2912(this: *mut Self) {
        Self::__base_destruct_at_end_ContextChainElement_ptr(
            this,
            __vector_layout_f9b4::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ContextChainElement_ptr(
        this: *mut Self,
        __new_last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    ) {
        let mut soon_to_be_end = __vector_layout_f9b4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::destroy_ContextChainElement_0(*__vector_layout_f9b4::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_f9b4::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ContextChainElement_ref(
        this: *mut Self,
        __args: *const DebugEvaluate_ContextBuilder_ContextChainElement,
    ) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
        rt::local!(v, __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement>);
        __Cr___split_buffer_03b59::<DebugEvaluate_ContextBuilder_ContextChainElement>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f9b4::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3e7f::end(v as *mut __split_buffer_size_layout_3e7f);
        allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::construct_3487(
            *__vector_layout_f9b4::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3e7f::__set_sentinel(v as *mut __split_buffer_size_layout_3e7f, end);
        __vector_layout_f9b4::__relocate___split_buffer_9bcd_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ContextChainElement_ref(
        this: *mut Self,
        __args: *const DebugEvaluate_ContextBuilder_ContextChainElement,
    ) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::construct_3487(
                *__vector_layout_f9b4::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f9b4::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f9b4::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ContextChainElement_ref(this, __args);
        }
        __vector_layout_f9b4::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl DeferredFinalizationJobDataList {
    #[inline]
    pub unsafe fn __Cr_dtor_7d269(this: *mut Self) {
        DeferredFinalizationJobDataList___destroy_vector::__Cr_call_62caa(
            &mut DeferredFinalizationJobDataList___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_366f0(this: *mut Self) {
        Self::__base_destruct_at_end_DeferredFinalizationJobData_ptr(
            this,
            __vector_layout_e55f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DeferredFinalizationJobData_ptr(
        this: *mut Self,
        __new_last: *mut DeferredFinalizationJobData,
    ) {
        let mut soon_to_be_end = __vector_layout_e55f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DeferredFinalizationJobData>>::destroy_DeferredFinalizationJobData_0(
                *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e55f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_4945(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Handle<SharedFunctionInfo>,
        __args_3: *mut unique_ptr_UnoptimizedCompilationJob,
    ) -> *mut DeferredFinalizationJobData {
        rt::local!(v, __Cr___split_buffer_03b59<DeferredFinalizationJobData>);
        __Cr___split_buffer_03b59::<DeferredFinalizationJobData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a6a0::end(v as *mut __split_buffer_size_layout_a6a0);
        allocator_traits::<allocator<DeferredFinalizationJobData>>::construct_51c0(
            *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_a6a0::__set_sentinel(v as *mut __split_buffer_size_layout_a6a0, end);
        __vector_layout_e55f::__relocate___split_buffer_2d6a_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_31d4(
        this: *mut Self,
        __args: *mut *mut LocalIsolate,
        __args_2: *mut Handle<SharedFunctionInfo>,
        __args_3: *mut unique_ptr_UnoptimizedCompilationJob,
    ) -> *mut DeferredFinalizationJobData {
        rt::local!(v, __Cr___split_buffer_03b59<DeferredFinalizationJobData>);
        __Cr___split_buffer_03b59::<DeferredFinalizationJobData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a6a0::end(v as *mut __split_buffer_size_layout_a6a0);
        allocator_traits::<allocator<DeferredFinalizationJobData>>::construct_e80f(
            *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_a6a0::__set_sentinel(v as *mut __split_buffer_size_layout_a6a0, end);
        __vector_layout_e55f::__relocate___split_buffer_2d6a_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_b8c6(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Handle<SharedFunctionInfo>,
        __args_3: *mut unique_ptr_UnoptimizedCompilationJob,
    ) -> *mut DeferredFinalizationJobData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DeferredFinalizationJobData>>::construct_51c0(
                *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e55f::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout_e55f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_4945(this, __args, __args_2, __args_3);
        }
        __vector_layout_e55f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_7f97(
        this: *mut Self,
        __args: *mut *mut LocalIsolate,
        __args_2: *mut Handle<SharedFunctionInfo>,
        __args_3: *mut unique_ptr_UnoptimizedCompilationJob,
    ) -> *mut DeferredFinalizationJobData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DeferredFinalizationJobData>>::construct_e80f(
                *__vector_layout_e55f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e55f::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout_e55f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_31d4(this, __args, __args_2, __args_3);
        }
        __vector_layout_e55f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PooledVirtualMemory {
    #[inline]
    pub unsafe fn __Cr_dtor_5b19b(this: *mut Self) {
        vector_PooledVirtualMemory___destroy_vector::__Cr_call_488a6(
            &mut vector_PooledVirtualMemory___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_PooledVirtualMemory_ref(this: *mut Self, __x: *mut MemoryPool_PooledVirtualMemory) {
        Self::emplace_back_PooledVirtualMemory(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_c61b9(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::destroy_PooledVirtualMemory_0(
            *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
            __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_8573::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn insert_4b2c(
        this: *mut Self,
        __position: __wrap_iter<*const MemoryPool_PooledVirtualMemory>,
        __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    ) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
        Self::__insert_with_size_18f3(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_268cb::<MemoryPool_PooledVirtualMemory>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_57f53(this: *mut Self) {
        Self::__base_destruct_at_end_PooledVirtualMemory_ptr(
            this,
            __vector_layout_8573::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_caf4(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __n: isize,
        __position: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __copy_n_3ce5(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledVirtualMemory_ptr(
        this: *mut Self,
        __new_last: *mut MemoryPool_PooledVirtualMemory,
    ) {
        Self::__base_destruct_at_end_PooledVirtualMemory_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PooledVirtualMemory_ptr(
        this: *mut Self,
        __new_last: *mut MemoryPool_PooledVirtualMemory,
    ) {
        let mut soon_to_be_end = __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::destroy_PooledVirtualMemory_0(
                *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8573::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3d1e(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __n: usize,
    ) {
        let mut tx = vector_PooledVirtualMemory__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_17f8(
            __vector_layout_8573::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PooledVirtualMemory(
        this: *mut Self,
        __args: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        rt::local!(v, __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>);
        __Cr___split_buffer_03b59::<MemoryPool_PooledVirtualMemory>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0763::end(v as *mut __split_buffer_size_layout_0763);
        allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(
            *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0763::__set_sentinel(v as *mut __split_buffer_size_layout_0763, end);
        __vector_layout_8573::__relocate___split_buffer_1b45_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PooledVirtualMemory(
        this: *mut Self,
        __args: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(
                *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_8573::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PooledVirtualMemory(this, __args);
        }
        __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_PooledVirtualMemory_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const MemoryPool_PooledVirtualMemory>,
        __last: __wrap_iter<*const MemoryPool_PooledVirtualMemory>,
    ) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<MemoryPool_PooledVirtualMemory>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_8573::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            MemoryPool_PooledVirtualMemory,
        >(
            __first, Self::begin(this)
        ));
        if !__Cr_op_eq_T_T_1f82b::<MemoryPool_PooledVirtualMemory>(__first, __last) {
            Self::__destruct_at_end_PooledVirtualMemory_ptr(
                this,
                move__addd(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<MemoryPool_PooledVirtualMemory>(__last, __first)),
                    __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __move_range_PooledVirtualMemory_ptr(
        this: *mut Self,
        __from_s: *mut MemoryPool_PooledVirtualMemory,
        __from_e: *mut MemoryPool_PooledVirtualMemory,
        __to: *mut MemoryPool_PooledVirtualMemory,
    ) {
        let old_last = __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_PooledVirtualMemory__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(
                    *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_5b2c(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_18f3(
        this: *mut Self,
        __position: __wrap_iter<*const MemoryPool_PooledVirtualMemory>,
        __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __n: isize,
    ) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
        let mut p = __vector_layout_8573::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            MemoryPool_PooledVirtualMemory,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_8573::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_8573::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_aeee3::<MemoryPool_PooledVirtualMemory>(__first, dx);
                    Self::__construct_at_end_3d1e(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_PooledVirtualMemory_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_caf4(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_PooledVirtualMemory_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_caf4(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>);
                __Cr___split_buffer_03b59::<MemoryPool_PooledVirtualMemory>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_8573::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_8573::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<MemoryPool_PooledVirtualMemory>::__construct_at_end_with_size_a2fd(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_8573::__relocate_with_pivot___split_buffer_1b45_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_PerClientSafepointData {
    #[inline]
    pub unsafe fn __Cr_dtor_0051d(this: *mut Self) {
        vector_PerClientSafepointData___destroy_vector::__Cr_call_c8ccb(
            &mut vector_PerClientSafepointData___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_c7b91(this: *mut Self) {
        Self::__base_destruct_at_end_PerClientSafepointData_ptr(
            this,
            __vector_layout_21a0::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PerClientSafepointData_ptr(
        this: *mut Self,
        __new_last: *mut PerClientSafepointData,
    ) {
        let mut soon_to_be_end = __vector_layout_21a0::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PerClientSafepointData>>::destroy_PerClientSafepointData_0(
                *__vector_layout_21a0::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_21a0::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_Isolate_ptr_ref_1060(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut PerClientSafepointData {
        rt::local!(v, __Cr___split_buffer_03b59<PerClientSafepointData>);
        __Cr___split_buffer_03b59::<PerClientSafepointData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_21a0::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_289c::end(v as *mut __split_buffer_size_layout_289c);
        allocator_traits::<allocator<PerClientSafepointData>>::construct_ee6b(
            *__vector_layout_21a0::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_289c::__set_sentinel(v as *mut __split_buffer_size_layout_289c, end);
        __vector_layout_21a0::__relocate___split_buffer_41c9_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_Isolate_ptr_ref_1091(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut PerClientSafepointData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PerClientSafepointData>>::construct_ee6b(
                *__vector_layout_21a0::__alloc(&raw mut (*this).__layout_),
                __vector_layout_21a0::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_21a0::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_Isolate_ptr_ref_1060(this, __args);
        }
        __vector_layout_21a0::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PooledPage {
    #[inline]
    pub unsafe fn __Cr_dtor_86f37(this: *mut Self) {
        vector_PooledPage___destroy_vector::__Cr_call_cb7fc(&mut vector_PooledPage___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_PooledPage_ref(this: *mut Self, __x: *mut PooledPage) {
        Self::emplace_back_PooledPage(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_fdd4d(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<PooledPage>>::destroy_PooledPage_0(
            *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
            __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_PooledPage_allocator_PooledPage::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn insert_d739(
        this: *mut Self,
        __position: __wrap_iter<*const PooledPage>,
        __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __last: move_iterator<__wrap_iter<*mut PooledPage>>,
    ) -> __wrap_iter<*mut PooledPage> {
        Self::__insert_with_size_a101(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_268cb::<PooledPage>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_d453a(this: *mut Self) {
        Self::__base_destruct_at_end_PooledPage_ptr(
            this,
            __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_c1f8(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __n: isize,
        __position: *mut PooledPage,
    ) {
        __copy_n_d37e(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PooledPage_ptr(this: *mut Self, __new_last: *mut PooledPage) {
        Self::__base_destruct_at_end_PooledPage_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PooledPage_ptr(this: *mut Self, __new_last: *mut PooledPage) {
        let mut soon_to_be_end = __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PooledPage>>::destroy_PooledPage_0(
                *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PooledPage_allocator_PooledPage::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_3763(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __last: move_iterator<__wrap_iter<*mut PooledPage>>,
        __n: usize,
    ) {
        let mut tx = vector_PooledPage__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_b6cf(
            __vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PooledPage(this: *mut Self, __args: *mut PooledPage) -> *mut PooledPage {
        rt::local!(v, __Cr___split_buffer_03b59<PooledPage>);
        __Cr___split_buffer_03b59::<PooledPage>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3a54::end(v as *mut __split_buffer_size_layout_3a54);
        allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(
            *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3a54::__set_sentinel(v as *mut __split_buffer_size_layout_3a54, end);
        __vector_layout_PooledPage_allocator_PooledPage::__relocate___split_buffer_PooledPage_0b7f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PooledPage(this: *mut Self, __args: *mut PooledPage) -> *mut PooledPage {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(
                *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_PooledPage_allocator_PooledPage::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PooledPage(this, __args);
        }
        __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_PooledPage_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const PooledPage>,
    ) -> __wrap_iter<*mut PooledPage> {
        rt::check!(!op_eq_194::<PooledPage>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<PooledPage>(__position, Self::cbegin(this));
        let p = __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_PooledPage_ptr(
            this,
            move__PooledPage_ptr_PooledPage_ptr(
                p.add(1),
                __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_PooledPage_ptr___wrap_iter_co(
        this: *mut Self,
        __first: __wrap_iter<*const PooledPage>,
        __last: __wrap_iter<*const PooledPage>,
    ) -> __wrap_iter<*mut PooledPage> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<PooledPage>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<PooledPage>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<PooledPage>(__first, __last) {
            Self::__destruct_at_end_PooledPage_ptr(
                this,
                move__PooledPage_ptr_PooledPage_ptr(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<PooledPage>(__last, __first)),
                    __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __move_range_PooledPage_ptr(
        this: *mut Self,
        __from_s: *mut PooledPage,
        __from_e: *mut PooledPage,
        __to: *mut PooledPage,
    ) {
        let old_last = __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_PooledPage__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(
                    *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_PooledPage_ptr_PooledPage_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_a101(
        this: *mut Self,
        __position: __wrap_iter<*const PooledPage>,
        __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __last: move_iterator<__wrap_iter<*mut PooledPage>>,
        __n: isize,
    ) -> __wrap_iter<*mut PooledPage> {
        let mut p = __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<PooledPage>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_PooledPage_allocator_PooledPage::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __vector_layout_PooledPage_allocator_PooledPage::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_aeee3::<PooledPage>(__first, dx);
                    Self::__construct_at_end_3763(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_PooledPage_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_c1f8(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_PooledPage_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_c1f8(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<PooledPage>);
                __Cr___split_buffer_03b59::<PooledPage>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __vector_layout_PooledPage_allocator_PooledPage::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__vector_layout_PooledPage_allocator_PooledPage::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<PooledPage>::__construct_at_end_with_size_e4fc(v, __first, __n as usize);
                p = __vector_layout_PooledPage_allocator_PooledPage::__relocate_with_pivot___split_buffer_PooledPage_0b7f_ref(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl __Cr_vector_Chunk_c13ac {
    #[inline]
    pub unsafe fn __Cr_dtor_37d6d(this: *mut Self) {
        __Cr_vector_Chunk___destroy_vector_0045f::__Cr_call_d22df(&mut __Cr_vector_Chunk___destroy_vector_0045f::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3efa5(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Chunk_ptr_80d45(
            this,
            __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Chunk_ptr_80d45(
        this: *mut Self,
        __new_last: *mut Utf8ExternalStreamingStream_Chunk,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::destroy_Chunk_0(
                *__Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u8_ptr_ref_7308(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut Utf8ExternalStreamingStream_StreamPosition,
    ) -> *mut Utf8ExternalStreamingStream_Chunk {
        rt::local!(v, __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk>);
        __Cr___split_buffer_03b59::<Utf8ExternalStreamingStream_Chunk>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e3e8::end(v as *mut __split_buffer_size_layout_e3e8);
        allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::construct_Chunk_u8_ptr_ref_6c79(
            *__Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_e3e8::__set_sentinel(v as *mut __split_buffer_size_layout_e3e8, end);
        __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__relocate___split_buffer_Chunk_7c18_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u8_ptr_ref_7117(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut Utf8ExternalStreamingStream_StreamPosition,
    ) -> *mut Utf8ExternalStreamingStream_Chunk {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::construct_Chunk_u8_ptr_ref_6c79(
                *__Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
                __args_3,
            );
            __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u8_ptr_ref_7308(this, __args, __args_2, __args_3);
        }
        __Cr___vector_layout_Chunk_allocator_Chunk_71fcd::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_VirtualMemory {
    #[inline]
    pub unsafe fn __Cr_dtor_f65b0(this: *mut Self) {
        vector_VirtualMemory___destroy_vector::__Cr_call_7edd5(&mut vector_VirtualMemory___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_adbde(this: *mut Self) {
        Self::__base_destruct_at_end_VirtualMemory_ptr(
            this,
            __vector_layout_VirtualMemory_62da::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_VirtualMemory_ptr(this: *mut Self, __new_last: *mut VirtualMemory) {
        let mut soon_to_be_end = __vector_layout_VirtualMemory_62da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VirtualMemory>>::destroy_VirtualMemory_0(
                *__vector_layout_VirtualMemory_62da::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_VirtualMemory_62da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_af279(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<VirtualMemory>);
            __Cr___split_buffer_03b59::<VirtualMemory>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_VirtualMemory_62da::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_VirtualMemory_62da::__relocate___split_buffer_VirtualMemory_e62f_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_VirtualMemory(
        this: *mut Self,
        __args: *mut VirtualMemory,
    ) -> *mut VirtualMemory {
        rt::local!(v, __Cr___split_buffer_03b59<VirtualMemory>);
        __Cr___split_buffer_03b59::<VirtualMemory>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_VirtualMemory_62da::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_125b::end(v as *mut __split_buffer_size_layout_125b);
        allocator_traits::<allocator<VirtualMemory>>::construct_VirtualMemory_VirtualMemory_0(
            *__vector_layout_VirtualMemory_62da::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_125b::__set_sentinel(v as *mut __split_buffer_size_layout_125b, end);
        __vector_layout_VirtualMemory_62da::__relocate___split_buffer_VirtualMemory_e62f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_VirtualMemory(this: *mut Self, __args: *mut VirtualMemory) -> *mut VirtualMemory {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VirtualMemory>>::construct_VirtualMemory_VirtualMemory_0(
                *__vector_layout_VirtualMemory_62da::__alloc(&raw mut (*this).__layout_),
                __vector_layout_VirtualMemory_62da::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_VirtualMemory_62da::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_VirtualMemory(this, __args);
        }
        __vector_layout_VirtualMemory_62da::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_LoopUsedNodes {
    #[inline]
    pub unsafe fn __Cr_dtor_425f8(this: *mut Self) {
        vector_LoopUsedNodes___destroy_vector::__Cr_call_86d6b(&mut vector_LoopUsedNodes___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_LoopUsedNodes_ref(this: *mut Self, __x: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes) {
        Self::emplace_back_LoopUsedNodes(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_2f2fb(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::destroy_LoopUsedNodes_0(
            *__vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*this).__layout_),
            __vector_layout_LoopUsedNodes_b945::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_LoopUsedNodes_b945::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b9480(this: *mut Self) {
        Self::__base_destruct_at_end_LoopUsedNodes_ptr(
            this,
            __vector_layout_LoopUsedNodes_b945::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_LoopUsedNodes_ptr(
        this: *mut Self,
        __new_last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) {
        let mut soon_to_be_end = __vector_layout_LoopUsedNodes_b945::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::destroy_LoopUsedNodes_0(
                *__vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_LoopUsedNodes_b945::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_LoopUsedNodes(
        this: *mut Self,
        __args: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
        rt::local!(v, __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes>);
        __Cr___split_buffer_03b59::<LiveRangeAndNextUseProcessor_LoopUsedNodes>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_53b2::end(v as *mut __split_buffer_size_layout_53b2);
        allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::construct_LoopUsedNodes_LoopUsedNodes_0(*__vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_53b2::__set_sentinel(v as *mut __split_buffer_size_layout_53b2, end);
        __vector_layout_LoopUsedNodes_b945::__relocate___split_buffer_LoopUsedNodes_8c78_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_LoopUsedNodes(
        this: *mut Self,
        __args: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::construct_LoopUsedNodes_LoopUsedNodes_0(*__vector_layout_LoopUsedNodes_b945::__alloc(&raw mut (*this).__layout_), __vector_layout_LoopUsedNodes_b945::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_LoopUsedNodes_b945::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_LoopUsedNodes(this, __args);
        }
        __vector_layout_LoopUsedNodes_b945::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EntryBuilder {
    #[inline]
    pub unsafe fn __Cr_dtor_9d64b(this: *mut Self) {
        vector_EntryBuilder___destroy_vector::__Cr_call_186a0(&mut vector_EntryBuilder___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_112ba(this: *mut Self) {
        Self::__base_destruct_at_end_EntryBuilder_ptr(
            this,
            __vector_layout_EntryBuilder_891b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_EntryBuilder_ptr(
        this: *mut Self,
        __new_last: *mut DebugSideTableBuilder_EntryBuilder,
    ) {
        let mut soon_to_be_end = __vector_layout_EntryBuilder_891b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::destroy_EntryBuilder_ptr(
                *__vector_layout_EntryBuilder_891b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_EntryBuilder_891b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref_i32_vector_Value(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
        __args_3: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut DebugSideTableBuilder_EntryBuilder {
        rt::local!(v, __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder>);
        __Cr___split_buffer_03b59::<DebugSideTableBuilder_EntryBuilder>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EntryBuilder_891b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3df8::end(v as *mut __split_buffer_size_layout_3df8);
        allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::construct_EntryBuilder_ptr(
            *__vector_layout_EntryBuilder_891b::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_3df8::__set_sentinel(v as *mut __split_buffer_size_layout_3df8, end);
        __vector_layout_EntryBuilder_891b::__relocate___split_buffer_EntryBuilder_3e1b_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_i32_vector_Value(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
        __args_3: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut DebugSideTableBuilder_EntryBuilder {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::construct_EntryBuilder_ptr(
                *__vector_layout_EntryBuilder_891b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EntryBuilder_891b::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout_EntryBuilder_891b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref_i32_vector_Value(this, __args, __args_2, __args_3);
        }
        __vector_layout_EntryBuilder_891b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WeakScriptHandle {
    #[inline]
    pub unsafe fn __Cr_dtor_9a9ed(this: *mut Self) {
        vector_WeakScriptHandle___destroy_vector::__Cr_call_1e24a(&mut vector_WeakScriptHandle___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_58da7(this: *mut Self) {
        Self::__base_destruct_at_end_WeakScriptHandle_ptr(
            this,
            __vector_layout_WeakScriptHandle_006c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WeakScriptHandle_ptr(this: *mut Self, __new_last: *mut WeakScriptHandle) {
        Self::__base_destruct_at_end_WeakScriptHandle_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_WeakScriptHandle_ptr(this: *mut Self, __new_last: *mut WeakScriptHandle) {
        let mut soon_to_be_end = __vector_layout_WeakScriptHandle_006c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<WeakScriptHandle>>::destroy_WeakScriptHandle_0(
                *__vector_layout_WeakScriptHandle_006c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_WeakScriptHandle_006c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_44ea(
        this: *mut Self,
        __args: *mut DirectHandle<Script>,
        __args_2: *mut *mut Isolate,
    ) -> *mut WeakScriptHandle {
        rt::local!(v, __Cr___split_buffer_03b59<WeakScriptHandle>);
        __Cr___split_buffer_03b59::<WeakScriptHandle>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WeakScriptHandle_006c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b226::end(v as *mut __split_buffer_size_layout_b226);
        allocator_traits::<allocator<WeakScriptHandle>>::construct_WeakScriptHandle_1024(
            *__vector_layout_WeakScriptHandle_006c::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_b226::__set_sentinel(v as *mut __split_buffer_size_layout_b226, end);
        __vector_layout_WeakScriptHandle_006c::__relocate___split_buffer_WeakScriptHandle_e936_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_b034(
        this: *mut Self,
        __args: *mut DirectHandle<Script>,
        __args_2: *mut *mut Isolate,
    ) -> *mut WeakScriptHandle {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WeakScriptHandle>>::construct_WeakScriptHandle_1024(
                *__vector_layout_WeakScriptHandle_006c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WeakScriptHandle_006c::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_WeakScriptHandle_006c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_44ea(this, __args, __args_2);
        }
        __vector_layout_WeakScriptHandle_006c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_WeakScriptHandle_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const WeakScriptHandle>,
        __last: __wrap_iter<*const WeakScriptHandle>,
    ) -> __wrap_iter<*mut WeakScriptHandle> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<WeakScriptHandle>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_WeakScriptHandle_006c::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<WeakScriptHandle>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<WeakScriptHandle>(__first, __last) {
            Self::__destruct_at_end_WeakScriptHandle_ptr(
                this,
                move__89fb(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<WeakScriptHandle>(__last, __first)),
                    __vector_layout_WeakScriptHandle_006c::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_NameMap {
    #[inline]
    pub unsafe fn __Cr_dtor_ec6a5(this: *mut Self) {
        vector_NameMap___destroy_vector::__Cr_call_079f6(&mut vector_NameMap___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_0be29(this: *mut Self) {
        Self::__base_destruct_at_end_NameMap_ptr(
            this,
            __vector_layout_NameMap_allocator_NameMap::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_NameMap_ptr(this: *mut Self, __new_last: *mut AdaptiveMap<WireBytesRef>) {
        Self::__base_destruct_at_end_NameMap_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_NameMap_ptr(this: *mut Self, __new_last: *mut AdaptiveMap<WireBytesRef>) {
        let mut soon_to_be_end = __vector_layout_NameMap_allocator_NameMap::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_NameMap::destroy_NameMap_0(
                *__vector_layout_NameMap_allocator_NameMap::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_NameMap_allocator_NameMap::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_2a186(this: *mut Self, __n: usize) {
        let mut tx = vector_NameMap__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const AdaptiveMap<WireBytesRef> != new_end {
            allocator_traits_allocator_NameMap::construct_NameMap_0(
                *__vector_layout_NameMap_allocator_NameMap::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_73756(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_2a186(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>>);
                __Cr___split_buffer_03b59::<AdaptiveMap<WireBytesRef>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_NameMap_allocator_NameMap::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<AdaptiveMap<WireBytesRef>>::__Cr___construct_at_end_usize_9151c(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_NameMap_allocator_NameMap::__relocate___split_buffer_NameMap_f284_ref(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_NameMap_ptr(
                this,
                __vector_layout_NameMap_allocator_NameMap::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_CachedDebuggingCode {
    #[inline]
    pub unsafe fn __Cr_dtor_9d8a8(this: *mut Self) {
        vector_CachedDebuggingCode___destroy_vector::__Cr_call_0497a(
            &mut vector_CachedDebuggingCode___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_CachedDebuggingCode(
        this: *mut Self,
        __args: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        let mut tx = vector_CachedDebuggingCode__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(
            *__vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_67a2d(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::destroy_CachedDebuggingCode_0(
            *__vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
            __vector_layout_8b47::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_8b47::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_CachedDebuggingCode_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const DebugInfoImpl_CachedDebuggingCode>,
        __x: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __wrap_iter<*mut DebugInfoImpl_CachedDebuggingCode> {
        Self::emplace_CachedDebuggingCode(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_ba992(this: *mut Self) {
        Self::__base_destruct_at_end_CachedDebuggingCode_ptr(
            this,
            __vector_layout_8b47::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CachedDebuggingCode_ptr(
        this: *mut Self,
        __new_last: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        let mut soon_to_be_end = __vector_layout_8b47::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::destroy_CachedDebuggingCode_0(
                *__vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8b47::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_CachedDebuggingCode_ptr(
        this: *mut Self,
        __from_s: *mut DebugInfoImpl_CachedDebuggingCode,
        __from_e: *mut DebugInfoImpl_CachedDebuggingCode,
        __to: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        let old_last = __vector_layout_8b47::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_CachedDebuggingCode__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(
                    *__vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_215c(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_CachedDebuggingCode(
        this: *mut Self,
        __position: __wrap_iter<*const DebugInfoImpl_CachedDebuggingCode>,
        __args: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __wrap_iter<*mut DebugInfoImpl_CachedDebuggingCode> {
        let mut p = __vector_layout_8b47::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            DebugInfoImpl_CachedDebuggingCode,
        >(
            __position,
            Self::begin(this),
        ));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_8b47::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_CachedDebuggingCode(this, __args);
            } else {
                rt::local!(tmp, __temp_value<DebugInfoImpl_CachedDebuggingCode>);
                __temp_value::<DebugInfoImpl_CachedDebuggingCode>::ctor_CachedDebuggingCode(
                    tmp,
                    __vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_CachedDebuggingCode_ptr(this, p, end, p.add(1));
                DebugInfoImpl_CachedDebuggingCode::op_assign(
                    p,
                    __temp_value::<DebugInfoImpl_CachedDebuggingCode>::get(tmp),
                );
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode>);
            __Cr___split_buffer_03b59::<DebugInfoImpl_CachedDebuggingCode>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_8b47::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_8b47::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<DebugInfoImpl_CachedDebuggingCode>::emplace_back_CachedDebuggingCode(v, __args);
            p = __vector_layout_8b47::__relocate_with_pivot___split_buffer_f9c1_ref(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl __Cr_vector_Entry_37bb5 {
    #[inline]
    pub unsafe fn __Cr_dtor_d0f13(this: *mut Self) {
        __Cr_vector_Entry___destroy_vector_05907::__Cr_call_0bef9(&mut __Cr_vector_Entry___destroy_vector_05907::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_Entry_ref(this: *mut Self, __x: *mut DebugSideTable_Entry) {
        Self::emplace_back_Entry(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b0408(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Entry_ptr_83e51(
            this,
            __Cr___vector_layout_Entry_allocator_Entry_94db6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Entry_ptr_83e51(this: *mut Self, __new_last: *mut DebugSideTable_Entry) {
        let mut soon_to_be_end =
            __Cr___vector_layout_Entry_allocator_Entry_94db6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_6dcad(*__Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_Entry_allocator_Entry_94db6::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_13ea2(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<DebugSideTable_Entry>);
            __Cr___split_buffer_03b59::<DebugSideTable_Entry>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_Entry_allocator_Entry_94db6::__relocate___split_buffer_Entry_72c9_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Entry(
        this: *mut Self,
        __args: *mut DebugSideTable_Entry,
    ) -> *mut DebugSideTable_Entry {
        rt::local!(v, __Cr___split_buffer_03b59<DebugSideTable_Entry>);
        __Cr___split_buffer_03b59::<DebugSideTable_Entry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_04bf::end(v as *mut __split_buffer_size_layout_04bf);
        allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_b3286(*__Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_04bf::__set_sentinel(v as *mut __split_buffer_size_layout_04bf, end);
        __Cr___vector_layout_Entry_allocator_Entry_94db6::__relocate___split_buffer_Entry_72c9_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Entry(this: *mut Self, __args: *mut DebugSideTable_Entry) -> *mut DebugSideTable_Entry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_b3286(*__Cr___vector_layout_Entry_allocator_Entry_94db6::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_Entry_allocator_Entry_94db6::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_Entry_allocator_Entry_94db6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Entry(this, __args);
        }
        __Cr___vector_layout_Entry_allocator_Entry_94db6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __Cr_dtor_82f18(this: *mut Self) {
        vector_DeserializationUnit___destroy_vector::__Cr_call_dd12e(
            &mut vector_DeserializationUnit___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn insert_e029(
        this: *mut Self,
        __position: __wrap_iter<*const DeserializationUnit>,
        __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    ) -> __wrap_iter<*mut DeserializationUnit> {
        Self::__insert_with_size_870a(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_268cb::<DeserializationUnit>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_10571(this: *mut Self) {
        Self::__base_destruct_at_end_DeserializationUnit_ptr(
            this,
            __vector_layout_a831::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_3b39(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __n: isize,
        __position: *mut DeserializationUnit,
    ) {
        __copy_n_5cf5(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DeserializationUnit_ptr(
        this: *mut Self,
        __new_last: *mut DeserializationUnit,
    ) {
        let mut soon_to_be_end = __vector_layout_a831::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DeserializationUnit>>::destroy_DeserializationUnit_0(
                *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a831::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_e456(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __n: usize,
    ) {
        let mut tx = vector_DeserializationUnit__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0752(
            __vector_layout_a831::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DeserializationUnit(
        this: *mut Self,
        __args: *mut DeserializationUnit,
    ) -> *mut DeserializationUnit {
        rt::local!(v, __Cr___split_buffer_03b59<DeserializationUnit>);
        __Cr___split_buffer_03b59::<DeserializationUnit>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5ee9::end(v as *mut __split_buffer_size_layout_5ee9);
        allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(
            *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5ee9::__set_sentinel(v as *mut __split_buffer_size_layout_5ee9, end);
        __vector_layout_a831::__relocate___split_buffer_f156_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DeserializationUnit(
        this: *mut Self,
        __args: *mut DeserializationUnit,
    ) -> *mut DeserializationUnit {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(
                *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a831::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_a831::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DeserializationUnit(this, __args);
        }
        __vector_layout_a831::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_DeserializationUnit_ptr(
        this: *mut Self,
        __from_s: *mut DeserializationUnit,
        __from_e: *mut DeserializationUnit,
        __to: *mut DeserializationUnit,
    ) {
        let old_last = __vector_layout_a831::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_DeserializationUnit__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(
                    *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_2515(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_870a(
        this: *mut Self,
        __position: __wrap_iter<*const DeserializationUnit>,
        __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __n: isize,
    ) -> __wrap_iter<*mut DeserializationUnit> {
        let mut p = __vector_layout_a831::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            DeserializationUnit,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_a831::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_a831::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_aeee3::<DeserializationUnit>(__first, dx);
                    Self::__construct_at_end_e456(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_DeserializationUnit_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_3b39(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_DeserializationUnit_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_3b39(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DeserializationUnit>);
                __Cr___split_buffer_03b59::<DeserializationUnit>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_a831::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_a831::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DeserializationUnit>::__construct_at_end_with_size_7fd0(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_a831::__relocate_with_pivot___split_buffer_f156_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn __Cr_dtor_31be4(this: *mut Self) {
        vector_UnpublishedWasmCode___destroy_vector::__Cr_call_2a411(
            &mut vector_UnpublishedWasmCode___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn insert_5f3b(
        this: *mut Self,
        __position: __wrap_iter<*const UnpublishedWasmCode>,
        __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    ) -> __wrap_iter<*mut UnpublishedWasmCode> {
        Self::__insert_with_size_6c2f(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_268cb::<UnpublishedWasmCode>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_a10cc(this: *mut Self) {
        Self::__base_destruct_at_end_UnpublishedWasmCode_ptr(
            this,
            __vector_layout_0e0f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_61b1(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __n: isize,
        __position: *mut UnpublishedWasmCode,
    ) {
        __copy_n_52a0(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_UnpublishedWasmCode_ptr(
        this: *mut Self,
        __new_last: *mut UnpublishedWasmCode,
    ) {
        let mut soon_to_be_end = __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnpublishedWasmCode>>::destroy_UnpublishedWasmCode_0(
                *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0e0f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_6951(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __n: usize,
    ) {
        let mut tx = vector_UnpublishedWasmCode__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_934d(
            __vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_790d2(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<UnpublishedWasmCode>);
            __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_0e0f::__relocate___split_buffer_f2d4_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_a482(
        this: *mut Self,
        __args: *mut unique_ptr_WasmCode,
        __args_2: *mut unique_ptr_AssumptionsJournal,
    ) -> *mut UnpublishedWasmCode {
        rt::local!(v, __Cr___split_buffer_03b59<UnpublishedWasmCode>);
        __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3769::end(v as *mut __split_buffer_size_layout_3769);
        allocator_traits::<allocator<UnpublishedWasmCode>>::construct_6a64(
            *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_3769::__set_sentinel(v as *mut __split_buffer_size_layout_3769, end);
        __vector_layout_0e0f::__relocate___split_buffer_f2d4_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_UnpublishedWasmCode(
        this: *mut Self,
        __args: *mut UnpublishedWasmCode,
    ) -> *mut UnpublishedWasmCode {
        rt::local!(v, __Cr___split_buffer_03b59<UnpublishedWasmCode>);
        __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3769::end(v as *mut __split_buffer_size_layout_3769);
        allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(
            *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3769::__set_sentinel(v as *mut __split_buffer_size_layout_3769, end);
        __vector_layout_0e0f::__relocate___split_buffer_f2d4_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ef5a(
        this: *mut Self,
        __args: *mut unique_ptr_WasmCode,
        __args_2: *mut unique_ptr_AssumptionsJournal,
    ) -> *mut UnpublishedWasmCode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_6a64(
                *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_0e0f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_a482(this, __args, __args_2);
        }
        __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_UnpublishedWasmCode(
        this: *mut Self,
        __args: *mut UnpublishedWasmCode,
    ) -> *mut UnpublishedWasmCode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(
                *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0e0f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_UnpublishedWasmCode(this, __args);
        }
        __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_UnpublishedWasmCode_ptr(
        this: *mut Self,
        __from_s: *mut UnpublishedWasmCode,
        __from_e: *mut UnpublishedWasmCode,
        __to: *mut UnpublishedWasmCode,
    ) {
        let old_last = __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_UnpublishedWasmCode__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(
                    *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_f0c5(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_6c2f(
        this: *mut Self,
        __position: __wrap_iter<*const UnpublishedWasmCode>,
        __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __n: isize,
    ) -> __wrap_iter<*mut UnpublishedWasmCode> {
        let mut p = __vector_layout_0e0f::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            UnpublishedWasmCode,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_0e0f::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_0e0f::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_aeee3::<UnpublishedWasmCode>(__first, dx);
                    Self::__construct_at_end_6951(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_UnpublishedWasmCode_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_61b1(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_UnpublishedWasmCode_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_61b1(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<UnpublishedWasmCode>);
                __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_0e0f::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_0e0f::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<UnpublishedWasmCode>::__construct_at_end_with_size_6b2a(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_0e0f::__relocate_with_pivot___split_buffer_f2d4_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn __Cr_dtor_2d2a4(this: *mut Self) {
        vector_WasmCompilationResult___destroy_vector::__Cr_call_2cd2a(
            &mut vector_WasmCompilationResult___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_856c4(this: *mut Self) {
        Self::__base_destruct_at_end_WasmCompilationResult_ptr(
            this,
            __vector_layout_a394::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_WasmCompilationResult_ptr(
        this: *mut Self,
        __new_last: *mut WasmCompilationResult,
    ) {
        let mut soon_to_be_end = __vector_layout_a394::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<WasmCompilationResult>>::destroy_WasmCompilationResult_0(
                *__vector_layout_a394::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a394::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_WasmCompilationResult(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        rt::local!(v, __Cr___split_buffer_03b59<WasmCompilationResult>);
        __Cr___split_buffer_03b59::<WasmCompilationResult>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a394::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_04cf::end(v as *mut __split_buffer_size_layout_04cf);
        allocator_traits::<allocator<WasmCompilationResult>>::construct_1e72(
            *__vector_layout_a394::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_04cf::__set_sentinel(v as *mut __split_buffer_size_layout_04cf, end);
        __vector_layout_a394::__relocate___split_buffer_0c8f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_WasmCompilationResult(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmCompilationResult>>::construct_1e72(
                *__vector_layout_a394::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a394::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_a394::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_WasmCompilationResult(this, __args);
        }
        __vector_layout_a394::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_DelayedEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_eedd6(this: *mut Self) {
        vector_DelayedEntry___destroy_vector::__Cr_call_20957(&mut vector_DelayedEntry___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_DelayedEntry_ref(this: *mut Self, __x: *mut DefaultForegroundTaskRunner_DelayedEntry) {
        Self::emplace_back_DelayedEntry(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_6d31c(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::destroy_DelayedEntry_0(
            *__vector_layout_DelayedEntry_d287::__alloc(&raw mut (*this).__layout_),
            __vector_layout_DelayedEntry_d287::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_DelayedEntry_d287::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b3397(this: *mut Self) {
        Self::__base_destruct_at_end_DelayedEntry_ptr(
            this,
            __vector_layout_DelayedEntry_d287::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DelayedEntry_ptr(
        this: *mut Self,
        __new_last: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) {
        let mut soon_to_be_end = __vector_layout_DelayedEntry_d287::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::destroy_DelayedEntry_0(
                *__vector_layout_DelayedEntry_d287::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_DelayedEntry_d287::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DelayedEntry(
        this: *mut Self,
        __args: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
        rt::local!(v, __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry>);
        __Cr___split_buffer_03b59::<DefaultForegroundTaskRunner_DelayedEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_DelayedEntry_d287::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_99f0::end(v as *mut __split_buffer_size_layout_99f0);
        allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::construct_DelayedEntry_DelayedEntry_0(
            *__vector_layout_DelayedEntry_d287::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_99f0::__set_sentinel(v as *mut __split_buffer_size_layout_99f0, end);
        __vector_layout_DelayedEntry_d287::__relocate___split_buffer_DelayedEntry_37ea_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DelayedEntry(
        this: *mut Self,
        __args: *mut DefaultForegroundTaskRunner_DelayedEntry,
    ) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::construct_DelayedEntry_DelayedEntry_0(*__vector_layout_DelayedEntry_d287::__alloc(&raw mut (*this).__layout_), __vector_layout_DelayedEntry_d287::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_DelayedEntry_d287::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DelayedEntry(this, __args);
        }
        __vector_layout_DelayedEntry_d287::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EntryMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_70e7d(this: *mut Self) {
        vector_EntryMirror___destroy_vector::__Cr_call_8f8c3(&mut vector_EntryMirror___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_a5fee(this: *mut Self) {
        Self::__base_destruct_at_end_EntryMirror_ptr(
            this,
            __vector_layout_EntryMirror_bd7b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_EntryMirror_ptr(this: *mut Self, __new_last: *mut EntryMirror) {
        let mut soon_to_be_end = __vector_layout_EntryMirror_bd7b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EntryMirror>>::destroy_EntryMirror_0(
                *__vector_layout_EntryMirror_bd7b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_EntryMirror_bd7b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_EntryMirror(this: *mut Self, __args: *mut EntryMirror) -> *mut EntryMirror {
        rt::local!(v, __Cr___split_buffer_03b59<EntryMirror>);
        __Cr___split_buffer_03b59::<EntryMirror>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EntryMirror_bd7b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8d36::end(v as *mut __split_buffer_size_layout_8d36);
        allocator_traits::<allocator<EntryMirror>>::construct_EntryMirror_EntryMirror_0(
            *__vector_layout_EntryMirror_bd7b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8d36::__set_sentinel(v as *mut __split_buffer_size_layout_8d36, end);
        __vector_layout_EntryMirror_bd7b::__relocate___split_buffer_EntryMirror_b11e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_EntryMirror(this: *mut Self, __args: *mut EntryMirror) -> *mut EntryMirror {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EntryMirror>>::construct_EntryMirror_EntryMirror_0(
                *__vector_layout_EntryMirror_bd7b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EntryMirror_bd7b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_EntryMirror_bd7b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_EntryMirror(this, __args);
        }
        __vector_layout_EntryMirror_bd7b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_DisassemblyChunk {
    #[inline]
    pub unsafe fn __Cr_dtor_cd7ab(this: *mut Self) {
        vector_DisassemblyChunk___destroy_vector::__Cr_call_485ee(&mut vector_DisassemblyChunk___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_bdaa2(this: *mut Self) {
        Self::__base_destruct_at_end_DisassemblyChunk_ptr(
            this,
            __vector_layout_DisassemblyChunk_562c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DisassemblyChunk_ptr(this: *mut Self, __new_last: *mut DisassemblyChunk) {
        Self::__base_destruct_at_end_DisassemblyChunk_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DisassemblyChunk_ptr(this: *mut Self, __new_last: *mut DisassemblyChunk) {
        let mut soon_to_be_end = __vector_layout_DisassemblyChunk_562c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DisassemblyChunk>>::destroy_DisassemblyChunk_0(
                *__vector_layout_DisassemblyChunk_562c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_DisassemblyChunk_562c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_5161e(this: *mut Self, __n: usize) {
        let mut tx = vector_DisassemblyChunk__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DisassemblyChunk != new_end {
            allocator_traits::<allocator<DisassemblyChunk>>::construct_DisassemblyChunk_0(
                *__vector_layout_DisassemblyChunk_562c::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_6acf1(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_5161e(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DisassemblyChunk>);
                __Cr___split_buffer_03b59::<DisassemblyChunk>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_DisassemblyChunk_562c::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DisassemblyChunk>::__Cr___construct_at_end_usize_1c6e3(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_DisassemblyChunk_562c::__relocate___split_buffer_DisassemblyChunk_2e23_ref(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_DisassemblyChunk_ptr(
                this,
                __vector_layout_DisassemblyChunk_562c::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_InternalPropertyMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_ce49b(this: *mut Self) {
        vector_InternalPropertyMirror___destroy_vector::__Cr_call_539b3(
            &mut vector_InternalPropertyMirror___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_InternalPropertyMirror_ref(this: *mut Self, __x: *mut InternalPropertyMirror) {
        Self::emplace_back_InternalPropertyMirror(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ae713(this: *mut Self) {
        Self::__base_destruct_at_end_InternalPropertyMirror_ptr(
            this,
            __vector_layout_102d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_InternalPropertyMirror_ptr(
        this: *mut Self,
        __new_last: *mut InternalPropertyMirror,
    ) {
        let mut soon_to_be_end = __vector_layout_102d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<InternalPropertyMirror>>::destroy_InternalPropertyMirror_0(
                *__vector_layout_102d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_102d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_InternalPropertyMirror(
        this: *mut Self,
        __args: *mut InternalPropertyMirror,
    ) -> *mut InternalPropertyMirror {
        rt::local!(v, __Cr___split_buffer_03b59<InternalPropertyMirror>);
        __Cr___split_buffer_03b59::<InternalPropertyMirror>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_102d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_036c::end(v as *mut __split_buffer_size_layout_036c);
        allocator_traits::<allocator<InternalPropertyMirror>>::construct_1220(
            *__vector_layout_102d::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_036c::__set_sentinel(v as *mut __split_buffer_size_layout_036c, end);
        __vector_layout_102d::__relocate___split_buffer_eba0_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_InternalPropertyMirror(
        this: *mut Self,
        __args: *mut InternalPropertyMirror,
    ) -> *mut InternalPropertyMirror {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<InternalPropertyMirror>>::construct_1220(
                *__vector_layout_102d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_102d::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_102d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_InternalPropertyMirror(this, __args);
        }
        __vector_layout_102d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PrivatePropertyMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_52c8d(this: *mut Self) {
        vector_PrivatePropertyMirror___destroy_vector::__Cr_call_52d51(
            &mut vector_PrivatePropertyMirror___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_c4a8f(this: *mut Self) {
        Self::__base_destruct_at_end_PrivatePropertyMirror_ptr(
            this,
            __vector_layout_6f61::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PrivatePropertyMirror_ptr(
        this: *mut Self,
        __new_last: *mut PrivatePropertyMirror,
    ) {
        let mut soon_to_be_end = __vector_layout_6f61::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PrivatePropertyMirror>>::destroy_PrivatePropertyMirror_0(
                *__vector_layout_6f61::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6f61::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PrivatePropertyMirror(
        this: *mut Self,
        __args: *mut PrivatePropertyMirror,
    ) -> *mut PrivatePropertyMirror {
        rt::local!(v, __Cr___split_buffer_03b59<PrivatePropertyMirror>);
        __Cr___split_buffer_03b59::<PrivatePropertyMirror>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6f61::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_4213_b4213::end(v as *mut __Cr___split_buffer_size_layout_4213_b4213);
        allocator_traits::<allocator<PrivatePropertyMirror>>::construct_41d2(
            *__vector_layout_6f61::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_4213_b4213::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_4213_b4213,
            end,
        );
        __vector_layout_6f61::__relocate___split_buffer_b54f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PrivatePropertyMirror(
        this: *mut Self,
        __args: *mut PrivatePropertyMirror,
    ) -> *mut PrivatePropertyMirror {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PrivatePropertyMirror>>::construct_41d2(
                *__vector_layout_6f61::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6f61::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6f61::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PrivatePropertyMirror(this, __args);
        }
        __vector_layout_6f61::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PropertyMirror {
    #[inline]
    pub unsafe fn __Cr_dtor_9dbb1(this: *mut Self) {
        vector_PropertyMirror___destroy_vector::__Cr_call_74aa1(&mut vector_PropertyMirror___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_PropertyMirror_ref(this: *mut Self, __x: *mut PropertyMirror) {
        Self::emplace_back_PropertyMirror(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_43103(this: *mut Self) {
        Self::__base_destruct_at_end_PropertyMirror_ptr(
            this,
            __vector_layout_PropertyMirror_6d54::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PropertyMirror_ptr(this: *mut Self, __new_last: *mut PropertyMirror) {
        let mut soon_to_be_end = __vector_layout_PropertyMirror_6d54::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PropertyMirror>>::destroy_PropertyMirror_0(
                *__vector_layout_PropertyMirror_6d54::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_PropertyMirror_6d54::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PropertyMirror(
        this: *mut Self,
        __args: *mut PropertyMirror,
    ) -> *mut PropertyMirror {
        rt::local!(v, __Cr___split_buffer_03b59<PropertyMirror>);
        __Cr___split_buffer_03b59::<PropertyMirror>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_PropertyMirror_6d54::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_54b1::end(v as *mut __split_buffer_size_layout_54b1);
        allocator_traits::<allocator<PropertyMirror>>::construct_PropertyMirror_PropertyMirror_0(
            *__vector_layout_PropertyMirror_6d54::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_54b1::__set_sentinel(v as *mut __split_buffer_size_layout_54b1, end);
        __vector_layout_PropertyMirror_6d54::__relocate___split_buffer_PropertyMirror_4230_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PropertyMirror(this: *mut Self, __args: *mut PropertyMirror) -> *mut PropertyMirror {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PropertyMirror>>::construct_PropertyMirror_PropertyMirror_0(
                *__vector_layout_PropertyMirror_6d54::__alloc(&raw mut (*this).__layout_),
                __vector_layout_PropertyMirror_6d54::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_PropertyMirror_6d54::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PropertyMirror(this, __args);
        }
        __vector_layout_PropertyMirror_6d54::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_String16 {
    #[inline]
    pub unsafe fn __Cr_dtor_2ee67(this: *mut Self) {
        vector_String16___destroy_vector::__Cr_call_28bce(&mut vector_String16___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_String16_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_String16_allocator_String16::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<String16>>::select_on_container_copy_construction(
                *__vector_layout_String16_allocator_String16::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_9a0e(
            this,
            __vector_layout_String16_allocator_String16::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_String16_allocator_String16::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_String16_ref_5dfd9(this: *mut Self, __x: *const String16) {
        Self::emplace_back_String16_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_String16_ref_72965(this: *mut Self, __x: *mut String16) {
        Self::emplace_back_String16(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_daae3(this: *mut Self) {
        Self::__base_destruct_at_end_String16_ptr(
            this,
            __vector_layout_String16_allocator_String16::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9a0e(
        this: *mut Self,
        __first: *const String16,
        __last: *const String16,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_String16___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_String16___destroy_vector>(
            &raw mut guard,
            vector_String16___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_4845(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_String16___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_String16_ptr(this: *mut Self, __new_last: *mut String16) {
        Self::__base_destruct_at_end_String16_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_String16_ptr(this: *mut Self, __new_last: *mut String16) {
        let mut soon_to_be_end = __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<String16>>::destroy_String16_ptr(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_String16_allocator_String16::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_4845(
        this: *mut Self,
        __first: *const String16,
        __last: *const String16,
        __n: usize,
    ) {
        let mut tx = vector_String16__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_80b4(
            __vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_87c82(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<String16>);
            __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_18be7(this: *mut Self) -> *mut String16 {
        rt::local!(v, __Cr___split_buffer_03b59<String16>);
        __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4428::end(v as *mut __split_buffer_size_layout_4428);
        allocator_traits::<allocator<String16>>::construct_String16_0(
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_4428::__set_sentinel(v as *mut __split_buffer_size_layout_4428, end);
        __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_ptr_ref_usize_ref(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut usize,
    ) -> *mut String16 {
        rt::local!(v, __Cr___split_buffer_03b59<String16>);
        __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4428::end(v as *mut __split_buffer_size_layout_4428);
        allocator_traits::<allocator<String16>>::construct_String16_i8_ptr_ref_usize_ref_0(
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_4428::__set_sentinel(v as *mut __split_buffer_size_layout_4428, end);
        __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_String16_ref(this: *mut Self, __args: *const String16) -> *mut String16 {
        rt::local!(v, __Cr___split_buffer_03b59<String16>);
        __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4428::end(v as *mut __split_buffer_size_layout_4428);
        allocator_traits::<allocator<String16>>::construct_String16_ptr(
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4428::__set_sentinel(v as *mut __split_buffer_size_layout_4428, end);
        __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_String16(this: *mut Self, __args: *mut String16) -> *mut String16 {
        rt::local!(v, __Cr___split_buffer_03b59<String16>);
        __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4428::end(v as *mut __split_buffer_size_layout_4428);
        allocator_traits::<allocator<String16>>::construct_String16_String16_0(
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4428::__set_sentinel(v as *mut __split_buffer_size_layout_4428, end);
        __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_b2484(this: *mut Self) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_String16_0(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_String16_allocator_String16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_18be7(this);
        }
        __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_i8_ptr_ref_usize_ref(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut usize,
    ) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_String16_i8_ptr_ref_usize_ref_0(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_String16_allocator_String16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_ptr_ref_usize_ref(this, __args, __args_2);
        }
        __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_String16_ref(this: *mut Self, __args: *const String16) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_String16_ptr(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_String16_allocator_String16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_String16_ref(this, __args);
        }
        __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_String16(this: *mut Self, __args: *mut String16) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_String16_String16_0(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_String16_allocator_String16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_String16(this, __args);
        }
        __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_String16_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const String16>,
        __last: __wrap_iter<*const String16>,
    ) -> __wrap_iter<*mut String16> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<String16>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_String16_allocator_String16::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<String16>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<String16>(__first, __last) {
            Self::__destruct_at_end_String16_ptr(
                this,
                move__String16_ptr_String16_ptr(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<String16>(__last, __first)),
                    __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_ProfileDescriptor {
    #[inline]
    pub unsafe fn __Cr_dtor_14735(this: *mut Self) {
        vector_ProfileDescriptor___destroy_vector::__Cr_call_490ba(
            &mut vector_ProfileDescriptor___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_ProfileDescriptor_ref(this: *mut Self, __x: *mut V8ProfilerAgentImpl_ProfileDescriptor) {
        Self::emplace_back_ProfileDescriptor(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_fc5ae(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::destroy_ProfileDescriptor_0(
            *__vector_layout_b7fc::__alloc(&raw mut (*this).__layout_),
            __vector_layout_b7fc::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_b7fc::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f4842(this: *mut Self) {
        Self::__base_destruct_at_end_ProfileDescriptor_ptr(
            this,
            __vector_layout_b7fc::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ProfileDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) {
        Self::__base_destruct_at_end_ProfileDescriptor_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ProfileDescriptor_ptr(
        this: *mut Self,
        __new_last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) {
        let mut soon_to_be_end = __vector_layout_b7fc::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::destroy_ProfileDescriptor_0(
                *__vector_layout_b7fc::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b7fc::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ProfileDescriptor(
        this: *mut Self,
        __args: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        rt::local!(v, __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor>);
        __Cr___split_buffer_03b59::<V8ProfilerAgentImpl_ProfileDescriptor>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b7fc::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_20a4::end(v as *mut __split_buffer_size_layout_20a4);
        allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::construct_071e(
            *__vector_layout_b7fc::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_20a4::__set_sentinel(v as *mut __split_buffer_size_layout_20a4, end);
        __vector_layout_b7fc::__relocate___split_buffer_6111_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ProfileDescriptor(
        this: *mut Self,
        __args: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::construct_071e(
                *__vector_layout_b7fc::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b7fc::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b7fc::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ProfileDescriptor(this, __args);
        }
        __vector_layout_b7fc::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_ProfileDescriptor_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const V8ProfilerAgentImpl_ProfileDescriptor>,
    ) -> __wrap_iter<*mut V8ProfilerAgentImpl_ProfileDescriptor> {
        rt::check!(!op_eq_194::<V8ProfilerAgentImpl_ProfileDescriptor>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<V8ProfilerAgentImpl_ProfileDescriptor>(__position, Self::cbegin(this));
        let p = __vector_layout_b7fc::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_ProfileDescriptor_ptr(
            this,
            move__7932(p.add(1), __vector_layout_b7fc::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_vector_u8 {
    #[inline]
    pub unsafe fn ctor_initializer_list_vector_u8(this: *mut Self, __il: initializer_list<vector_JsType>) {
        (*this).__layout_ = __vector_layout_vector_u8_allocator_vector_u8::new();
        Self::__init_with_size_bc4e(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn assign_const_vector_u8_ptr_0(
        this: *mut Self,
        __first: *const vector_JsType,
        __last: *const vector_JsType,
    ) {
        Self::__assign_with_size_dc4c(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<vector_JsType>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __il: initializer_list<vector_JsType>) {
        Self::assign_const_vector_u8_ptr_0(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __init_with_size_bc4e(
        this: *mut Self,
        __first: *const vector_JsType,
        __last: *const vector_JsType,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_vector_u8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_vector_u8___destroy_vector>(
            &raw mut guard,
            vector_vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_bd7f(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_vector_u8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_u8_ptr(this: *mut Self, __new_last: *mut vector_JsType) {
        Self::__Cr___base_destruct_at_end_T_2cd6d(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_a4b25(this: *mut Self) {
        if !__vector_layout_vector_u8_allocator_vector_u8::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_ebba5(this);
            allocator_traits::<allocator<vector_JsType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_u8_allocator_vector_u8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_vector_u8_allocator_vector_u8::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_vector_u8_allocator_vector_u8::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_bd7f(
        this: *mut Self,
        __first: *const vector_JsType,
        __last: *const vector_JsType,
        __n: usize,
    ) {
        let mut tx = vector_vector_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_11a0(
            __vector_layout_vector_u8_allocator_vector_u8::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_dc4c(
        this: *mut Self,
        __first: *const vector_JsType,
        __last: *const vector_JsType,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_6447(
                    __first,
                    size as isize,
                    __vector_layout_vector_u8_allocator_vector_u8::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_bd7f(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_6de6(
                    __first,
                    __last,
                    __vector_layout_vector_u8_allocator_vector_u8::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end_vector_u8_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_a4b25(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_bd7f(this, __first, __last, new_size);
        }
    }
}

impl vector_csub_match {
    #[inline]
    pub unsafe fn assign_const_csub_match_ptr_0(
        this: *mut Self,
        __first: *const sub_match<*const i8>,
        __last: *const sub_match<*const i8>,
    ) {
        Self::__assign_with_size_1e86(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<sub_match<*const i8>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_csub_match_ref(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_csub_match_ptr_0(
                this,
                __vector_layout_csub_match_allocator_csub_match::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_csub_match_allocator_csub_match::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_1e86(
        this: *mut Self,
        __first: *const sub_match<*const i8>,
        __last: *const sub_match<*const i8>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_7a8a(
                    __first,
                    size as isize,
                    __vector_layout_csub_match_allocator_csub_match::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_f81b1(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_43e5(
                    __first,
                    __last,
                    __vector_layout_csub_match_allocator_csub_match::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_f81b1(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn assign_usize_csub_match_ref(this: *mut Self, __n: usize, __u: *const sub_match<*const i8>) {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_csub_match_ptr_usize_csub_match(
                __vector_layout_csub_match_allocator_csub_match::__begin_ptr(&raw mut (*this).__layout_),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__Cr___construct_at_end_usize_T_68623(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(
                    this,
                    __vector_layout_csub_match_allocator_csub_match::__begin_ptr(&raw mut (*this).__layout_).add(__n),
                );
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, __n));
            Self::__Cr___construct_at_end_usize_T_68623(this, __n, __u);
        }
    }

    #[inline]
    pub unsafe fn resize_csub_match_ref(this: *mut Self, __new_size: usize, __x: *const sub_match<*const i8>) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_T_68623(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<sub_match<*const i8>>);
                __Cr___split_buffer_03b59::<sub_match<*const i8>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_csub_match_allocator_csub_match::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<sub_match<*const i8>>::__construct_at_end_csub_match_ref(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __vector_layout_csub_match_allocator_csub_match::__Cr___relocate_T_f0ad9(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_csub_match_allocator_csub_match::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn assign_b4a9(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
    ) {
        Self::__assign_with_size_e47a(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<WasmCompilationUnit>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn insert_eb7e(
        this: *mut Self,
        __position: __wrap_iter<*const WasmCompilationUnit>,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
    ) -> __wrap_iter<*mut WasmCompilationUnit> {
        Self::__insert_with_size_c1e5(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<WasmCompilationUnit>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_37cd(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
        __position: *mut WasmCompilationUnit,
    ) {
        __copy_n_39f5(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_5741(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: usize,
    ) {
        let mut tx = vector_WasmCompilationUnit__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6ad0(
            *__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_e47a(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_39f5(
                    __first,
                    size as isize,
                    __vector_layout_a1e8::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_5741(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_0578(__first, __last, __vector_layout_a1e8::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_5741(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref_a6c8(
        this: *mut Self,
        __args: i32,
        __args_2: ExecutionTier,
        __args_3: ForDebugging,
        __args_4: StrongAlias<ValidationFlagTag, bool>,
    ) -> *mut WasmCompilationUnit {
        rt::local!(v, __Cr___split_buffer_03b59<WasmCompilationUnit>);
        __Cr___split_buffer_03b59::<WasmCompilationUnit>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_463d::end(v as *mut __split_buffer_size_layout_463d);
        allocator_traits::<allocator<WasmCompilationUnit>>::construct_d195(
            *__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout_463d::__set_sentinel(v as *mut __split_buffer_size_layout_463d, end);
        __vector_layout_a1e8::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmCompilationUnit>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_7ba1(
        this: *mut Self,
        __args: i32,
        __args_2: ExecutionTier,
        __args_3: ForDebugging,
        __args_4: StrongAlias<ValidationFlagTag, bool>,
    ) -> *mut WasmCompilationUnit {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmCompilationUnit>>::construct_d195(
                *__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a1e8::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout_a1e8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref_a6c8(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout_a1e8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_WasmCompilationUnit_ptr(
        this: *mut Self,
        __from_s: *mut WasmCompilationUnit,
        __from_e: *mut WasmCompilationUnit,
        __to: *mut WasmCompilationUnit,
    ) {
        let old_last = __vector_layout_a1e8::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_WasmCompilationUnit__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<WasmCompilationUnit>>::__Cr_construct_T_T_T_361_17111::<
                    allocator<WasmCompilationUnit>,
                    WasmCompilationUnit,
                >(*__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_), pos, *i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_1c0af::<WasmCompilationUnit, 7>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_c1e5(
        this: *mut Self,
        __position: __wrap_iter<*const WasmCompilationUnit>,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
    ) -> __wrap_iter<*mut WasmCompilationUnit> {
        let mut p = __vector_layout_a1e8::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            WasmCompilationUnit,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_a1e8::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_a1e8::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<WasmCompilationUnit>(__first, dx);
                    Self::__construct_at_end_5741(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_WasmCompilationUnit_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_37cd(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_WasmCompilationUnit_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_37cd(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<WasmCompilationUnit>);
                __Cr___split_buffer_03b59::<WasmCompilationUnit>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_a1e8::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_a1e8::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<WasmCompilationUnit>::__Cr___construct_at_end_with_size_T_usize_796_9a187(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_a1e8::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<WasmCompilationUnit>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_V8StackTraceId {
    #[inline]
    pub unsafe fn push_back_V8StackTraceId_ref(this: *mut Self, __x: *const V8StackTraceId) {
        Self::emplace_back_V8StackTraceId_ref(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_9da05(this: *mut Self) -> *mut V8StackTraceId {
        rt::local!(v, __Cr___split_buffer_03b59<V8StackTraceId>);
        __Cr___split_buffer_03b59::<V8StackTraceId>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_119c::end(v as *mut __split_buffer_size_layout_119c);
        allocator_traits::<allocator<V8StackTraceId>>::construct_V8StackTraceId_0(
            *__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_119c::__set_sentinel(v as *mut __split_buffer_size_layout_119c, end);
        __vector_layout_V8StackTraceId_c064::__Cr___relocate_T_f0ad9(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_V8StackTraceId_ref(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        rt::local!(v, __Cr___split_buffer_03b59<V8StackTraceId>);
        __Cr___split_buffer_03b59::<V8StackTraceId>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_119c::end(v as *mut __split_buffer_size_layout_119c);
        allocator_traits::<allocator<V8StackTraceId>>::__Cr_construct_T_T_T_361_6f243::<
            allocator<V8StackTraceId>,
            V8StackTraceId,
        >(*__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_119c::__set_sentinel(v as *mut __split_buffer_size_layout_119c, end);
        __vector_layout_V8StackTraceId_c064::__Cr___relocate_T_f0ad9(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_540c5(this: *mut Self) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::construct_V8StackTraceId_0(
                *__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_),
                __vector_layout_V8StackTraceId_c064::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_V8StackTraceId_c064::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_9da05(this);
        }
        __vector_layout_V8StackTraceId_c064::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_V8StackTraceId_ref(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::__Cr_construct_T_T_T_361_6f243::<
                allocator<V8StackTraceId>,
                V8StackTraceId,
            >(
                *__vector_layout_V8StackTraceId_c064::__alloc(&raw mut (*this).__layout_),
                __vector_layout_V8StackTraceId_c064::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_V8StackTraceId_c064::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_V8StackTraceId_ref(this, __args);
        }
        __vector_layout_V8StackTraceId_c064::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_fc75 {
    #[inline]
    pub unsafe fn push_back_BasicPersistent_MicrotaskQueue_1c92_ref(
        this: *mut Self,
        __x: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        Self::emplace_back_060d(this, __x);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BasicPersistent_MicrotaskQueue_1c92_ptr(
        this: *mut Self,
        __new_last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        Self::__Cr___base_destruct_at_end_T_08867(this, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_cc79(
        this: *mut Self,
        __args: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) -> *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
        rt::local!(v, __split_buffer_4cba);
        __split_buffer_4cba::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9db3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2cb1::end(v as *mut __split_buffer_size_layout_2cb1);
        allocator_traits::<allocator_1ee2>::construct_15fd(
            *__vector_layout_9db3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2cb1::__set_sentinel(v as *mut __split_buffer_size_layout_2cb1, end);
        __vector_layout_9db3::__relocate___split_buffer_4cba_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_060d(
        this: *mut Self,
        __args: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) -> *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_1ee2>::construct_15fd(
                *__vector_layout_9db3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9db3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_9db3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_cc79(this, __args);
        }
        __vector_layout_9db3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_0ecf(
        this: *mut Self,
        __first: __wrap_iter_0ecf,
        __last: __wrap_iter_0ecf,
    ) -> __wrap_iter_eba5 {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_9db3::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
        >(
            __first, Self::begin(this)
        ));
        if !__Cr_op_eq_T_T_1f82b::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__first, __last) {
            Self::__destruct_at_end_BasicPersistent_MicrotaskQueue_1c92_ptr(
                this,
                move__1907(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(
                        __last, __first,
                    )),
                    __vector_layout_9db3::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_ExportData {
    #[inline]
    pub unsafe fn push_back_ExportData_ref(this: *mut Self, __x: *mut ExportData) {
        Self::emplace_back_ExportData(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ExportData(this: *mut Self, __args: *mut ExportData) -> *mut ExportData {
        rt::local!(v, __Cr___split_buffer_03b59<ExportData>);
        __Cr___split_buffer_03b59::<ExportData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ExportData_allocator_ExportData::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_bfaa::end(v as *mut __split_buffer_size_layout_bfaa);
        allocator_traits::<allocator<ExportData>>::construct_ExportData_ExportData_0(
            *__vector_layout_ExportData_allocator_ExportData::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_bfaa::__set_sentinel(v as *mut __split_buffer_size_layout_bfaa, end);
        __vector_layout_ExportData_allocator_ExportData::__relocate___split_buffer_ExportData_2e85_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ExportData(this: *mut Self, __args: *mut ExportData) -> *mut ExportData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ExportData>>::construct_ExportData_ExportData_0(
                *__vector_layout_ExportData_allocator_ExportData::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ExportData_allocator_ExportData::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ExportData_allocator_ExportData::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ExportData(this, __args);
        }
        __vector_layout_ExportData_allocator_ExportData::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_vector_ValueType {
    #[inline]
    pub unsafe fn __Cr_pop_back_afd3c(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<vector_ValueType>>::__Cr_destroy_T_T_372_1c663::<ValueType>(
            *__vector_layout_vector_ValueType_5738::__alloc(&raw mut (*this).__layout_),
            __vector_layout_vector_ValueType_5738::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_vector_ValueType_5738::__change_size(&raw mut (*this).__layout_, -1);
    }
}

impl vector_u16 {
    #[inline]
    pub unsafe fn insert_i8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size__ClassicAlgPolicy_i8_ptr_i8_ptr(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_f178b::<i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_const_i8_ptr_0___wrap_iter_const_u16_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_2fd8(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_const_u16_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_1beb(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<u16>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked__ClassicAlgPolicy_i8_ptr_0(
        this: *mut Self,
        mut __first: *mut i8,
        __n: isize,
        mut __position: *mut u16,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u16>);
                __temp_value::<u16>::ctor_allocator_u16_ref(
                    tmp,
                    __vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                    *__first,
                );
                *__position = *__temp_value::<u16>::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0_u16_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __n: isize,
        mut __position: *mut u16,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u16>);
                __temp_value::<u16>::ctor_allocator_u16_ref(
                    tmp,
                    __vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                    *__first,
                );
                *__position = *__temp_value::<u16>::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_33ad(
        this: *mut Self,
        mut __first: *const u16,
        __n: isize,
        mut __position: *mut u16,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u16>);
                __temp_value::<u16>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                    *__first,
                );
                *__position = *__temp_value::<u16>::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_i8_ptr_i8_ptr(this: *mut Self, __first: *mut i8, __last: *mut i8, __n: usize) {
        let mut tx = vector_u16__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u16_baf2(
            __vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_919_d5628(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) {
        let mut tx = vector_u16__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u16_0f4a(
            __vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size__ClassicAlgPolicy_i8_ptr_i8_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_u16_allocator_u16::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_u16_allocator_u16::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_ca4eb::<i8>(__first, dx);
                    Self::__construct_at_end_i8_ptr_i8_ptr(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked__ClassicAlgPolicy_i8_ptr_0(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked__ClassicAlgPolicy_i8_ptr_0(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u16>);
                __Cr___split_buffer_03b59::<u16>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u16>::__construct_at_end_with_size_i8_ptr(v, __first, __n as usize);
                p = __vector_layout_u16_allocator_u16::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<u16>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_2fd8(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const i8,
        __last: *const i8,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_u16_allocator_u16::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_u16_allocator_u16::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_92ef5::<i8>(__first, dx);
                    Self::__Cr___construct_at_end_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_919_d5628(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0_u16_ptr(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0_u16_ptr(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u16>);
                __Cr___split_buffer_03b59::<u16>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u16>::__Cr___construct_at_end_with_size_const_i8_ptr_i8_ptr_usize_796_1634a(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_u16_allocator_u16::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<u16>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_1beb(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_u16_allocator_u16::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_u16_allocator_u16::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_92ef5::<u16>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_c6e63(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_33ad(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_33ad(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u16>);
                __Cr___split_buffer_03b59::<u16>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u16>::__Cr___construct_at_end_with_size_T_usize_796_e75c9(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_u16_allocator_u16::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<u16>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_6be5e(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_f33e3(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u16>);
                __Cr___split_buffer_03b59::<u16>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u16>::__Cr___construct_at_end_usize_ab269(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_u16_allocator_u16::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<u16>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_u16_allocator_u16::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn insert_71e0(
        this: *mut Self,
        __position: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __last: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    ) -> __wrap_iter<*mut pair_span_const_u8_span_const_u8> {
        Self::__insert_with_size_aa95(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<pair_span_const_u8_span_const_u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_fad4(
        this: *mut Self,
        __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __n: isize,
        __position: *mut pair_span_const_u8_span_const_u8,
    ) {
        __copy_n_372f(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_e053(
        this: *mut Self,
        __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __last: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __n: usize,
    ) {
        let mut tx = vector_pair_span_const_u8_span_const_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_694b(
            __vector_layout_91cb::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_range_pair_span_const_u8_span_const_u8_ptr(
        this: *mut Self,
        __from_s: *mut pair_span_const_u8_span_const_u8,
        __from_e: *mut pair_span_const_u8_span_const_u8,
        __to: *mut pair_span_const_u8_span_const_u8,
    ) {
        let old_last = __vector_layout_91cb::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_pair_span_const_u8_span_const_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<pair_span_const_u8_span_const_u8>>::__Cr_construct_T_T_T_361_5c3b5::<
                    allocator<pair_span_const_u8_span_const_u8>,
                    pair_span_const_u8_span_const_u8,
                >(*__vector_layout_91cb::__alloc(&raw mut (*this).__layout_), pos, i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_ed48(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_aa95(
        this: *mut Self,
        __position: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __last: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
        __n: isize,
    ) -> __wrap_iter<*mut pair_span_const_u8_span_const_u8> {
        let mut p = __vector_layout_91cb::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            pair_span_const_u8_span_const_u8,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_91cb::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_91cb::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<pair_span_const_u8_span_const_u8>(__first, dx);
                    Self::__construct_at_end_e053(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_pair_span_const_u8_span_const_u8_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_fad4(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_pair_span_const_u8_span_const_u8_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_fad4(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8>);
                __Cr___split_buffer_03b59::<pair_span_const_u8_span_const_u8>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_91cb::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_91cb::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<pair_span_const_u8_span_const_u8>::__Cr___construct_at_end_with_size_T_usize_796_a380b(v, __first, __n as usize);
                p = __vector_layout_91cb::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_aa30 {
    #[inline]
    pub unsafe fn insert_e09a(
        this: *mut Self,
        __position: __wrap_iter<*const variant_HistogramUpdate_4b84>,
        __first: __wrap_iter<*mut variant_HistogramUpdate_4b84>,
        __last: __wrap_iter<*mut variant_HistogramUpdate_4b84>,
    ) -> __wrap_iter<*mut variant_HistogramUpdate_4b84> {
        Self::__insert_with_size_fcca(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<variant_HistogramUpdate_4b84>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_fcca(
        this: *mut Self,
        __position: __wrap_iter<*const variant_HistogramUpdate_4b84>,
        __first: __wrap_iter<*mut variant_HistogramUpdate_4b84>,
        __last: __wrap_iter<*mut variant_HistogramUpdate_4b84>,
        __n: isize,
    ) -> __wrap_iter<*mut variant_HistogramUpdate_4b84> {
        let mut p = __vector_layout_628c::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            variant_HistogramUpdate_4b84,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_628c::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_628c::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<variant_HistogramUpdate_4b84>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_34147(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_8ed7b(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_0b1c7(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_8ed7b(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_0b1c7(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84>);
                __Cr___split_buffer_03b59::<variant_HistogramUpdate_4b84>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_628c::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_628c::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<variant_HistogramUpdate_4b84>::__construct_at_end_with_size_e0f6(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_628c::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_JsType {
    #[inline]
    pub unsafe fn insert_const_i8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_eea6(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_const_u8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const u8,
        __last: *const u8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_2075(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_99e0(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_5e96(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_6236(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u16_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_c41d(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<u16>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_u8_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *mut u8,
        __last: *mut u8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size__ClassicAlgPolicy_u8_ptr_u8_ptr(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_f178b::<u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_initializer_list_u8(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __il: initializer_list<u8>,
    ) -> __wrap_iter<*mut u8> {
        Self::insert_const_u8_ptr_0(this, __position, __il.begin(), __il.end())
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0(
        this: *mut Self,
        mut __first: *const i8,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::ctor_allocator_u8_ref(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__first,
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_537c(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::ctor_allocator_u8_ref(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__first.op_deref(),
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_7689(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::ctor_allocator_u8_ref(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__first.op_deref(),
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_b309(
        this: *mut Self,
        mut __first: __wrap_iter<*const u16>,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::ctor_u16_ref(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__first.op_deref(),
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked__ClassicAlgPolicy_const_u8_ptr_0(
        this: *mut Self,
        __first: *const u8,
        __n: isize,
        __position: *mut u8,
    ) {
        __Cr___copy_n_T_isize_T_35_a3d21::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_f696(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __n: isize,
        __position: *mut u8,
    ) {
        __Cr___copy_n_T_isize_T_35_0f65d::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked__ClassicAlgPolicy_u8_ptr_0(
        this: *mut Self,
        __first: *mut u8,
        __n: isize,
        __position: *mut u8,
    ) {
        __Cr___copy_n_T_isize_T_35_9d6fd::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_919_fb4e7(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u8_a712(
            __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_f3f5(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: usize,
    ) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u8_be6a(
            __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_f88a(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u8_e5a3(
            __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_7091(
        this: *mut Self,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
        __n: usize,
    ) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u8_d3ba(
            __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_u8_ptr_u8_ptr(this: *mut Self, __first: *mut u8, __last: *mut u8, __n: usize) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_u8_9747(
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_usize_u8_ref(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        mut __n: usize,
        __x: *const u8,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) {
                let old_n = __n;
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                if __n > rt::ptr_diff(end, p) as usize {
                    let cx = __n.wrapping_sub(rt::ptr_diff(end, p) as usize);
                    Self::__Cr___construct_at_end_usize_T_8a4e3(this, cx, __x);
                    __n = __n.wrapping_sub(cx);
                }
                if __n > 0 {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.add(old_n));
                    let mut xr = pointer_traits::<*const u8>::pointer_to(__x);
                    if __is_pointer_in_range::<u8>(p, end, __x) {
                        xr = xr.add(old_n);
                    }
                    fill_n_T_usize_T_67::<u8>(p, __n, xr);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__construct_at_end_usize_T(v, __n, __x);
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_eea6(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const i8,
        __last: *const i8,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_92ef5::<i8>(__first, dx);
                    Self::__Cr___construct_at_end_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_919_fb4e7(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_i8_ptr_0(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_with_size_const_i8_ptr_i8_ptr_usize_796_12c58(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_2075(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const u8,
        __last: *const u8,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_92ef5::<u8>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_c9237(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_u8_ptr_0(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked__ClassicAlgPolicy_const_u8_ptr_0(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_with_size_T_usize_796_e75c9(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_99e0(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<i8>(__first, dx);
                    Self::__construct_at_end_f3f5(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_537c(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_537c(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__construct_at_end_with_size___wrap_iter_i8_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_5e96(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<i8>(__first, dx);
                    Self::__construct_at_end_f88a(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_7689(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_7689(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__construct_at_end_with_size___wrap_iter_const_i8_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_6236(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<u8>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_bb8c9(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_f696(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_f696(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_with_size_T_usize_796_f6c97(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_c41d(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<u16>(__first, dx);
                    Self::__construct_at_end_7091(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_b309(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_b309(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__construct_at_end_with_size___wrap_iter_const_u16_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size__ClassicAlgPolicy_u8_ptr_u8_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *mut u8,
        __last: *mut u8,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_ca4eb::<u8>(__first, dx);
                    Self::__construct_at_end_u8_ptr_u8_ptr(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked__ClassicAlgPolicy_u8_ptr_0(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked__ClassicAlgPolicy_u8_ptr_0(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_with_size_T_usize_796_c55c3(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn insert_WasmCode_ptr_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const *mut WasmCode>,
        __first: *mut *mut WasmCode,
        __last: *mut *mut WasmCode,
    ) -> __wrap_iter<*mut *mut WasmCode> {
        Self::__insert_with_size_ec6d(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_f178b::<*mut WasmCode>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_98e0(
        this: *mut Self,
        __first: *mut *mut WasmCode,
        __n: isize,
        __position: *mut *mut WasmCode,
    ) {
        __Cr___copy_n_T_isize_T_35_9bd7d::<*mut WasmCode>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_ec6d(
        this: *mut Self,
        __position: __wrap_iter<*const *mut WasmCode>,
        __first: *mut *mut WasmCode,
        __last: *mut *mut WasmCode,
        __n: isize,
    ) -> __wrap_iter<*mut *mut WasmCode> {
        let mut p = __vector_layout_WasmCode_ptr_aa85::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<*mut WasmCode>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_WasmCode_ptr_aa85::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_WasmCode_ptr_aa85::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_ca4eb::<*mut WasmCode>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_4775b(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_98e0(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_98e0(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<*mut WasmCode>);
                __Cr___split_buffer_03b59::<*mut WasmCode>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_WasmCode_ptr_aa85::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_WasmCode_ptr_aa85::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<*mut WasmCode>::__Cr___construct_at_end_with_size_T_usize_796_c55c3(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_WasmCode_ptr_aa85::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<*mut WasmCode>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_c341 {
    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_array_PersistentNode_256_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_array_PersistentNode_256,
    ) {
        Self::__Cr___base_destruct_at_end_T_37dc1(this, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_9b81(
        this: *mut Self,
        __first: __wrap_iter<*const unique_ptr_array_PersistentNode_256>,
        __last: __wrap_iter<*const unique_ptr_array_PersistentNode_256>,
    ) -> __wrap_iter<*mut unique_ptr_array_PersistentNode_256> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<unique_ptr_array_PersistentNode_256>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_308a::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            unique_ptr_array_PersistentNode_256,
        >(
            __first, Self::begin(this)
        ));
        if !__Cr_op_eq_T_T_1f82b::<unique_ptr_array_PersistentNode_256>(__first, __last) {
            Self::__destruct_at_end_unique_ptr_array_PersistentNode_256_ptr(
                this,
                move__536f(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<unique_ptr_array_PersistentNode_256>(__last, __first)),
                    __vector_layout_308a::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for __Cr_vector_Entry__ConstructTransaction_7ecad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry__ConstructTransaction_7ecad) {
        __Cr_vector_Entry__ConstructTransaction_7ecad::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Entry__ConstructTransaction_4e8a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry__ConstructTransaction_4e8a8) {
        __Cr_vector_Entry__ConstructTransaction_4e8a8::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BigO__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BigO__ConstructTransaction) {
        vector_BigO__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_i8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i8__ConstructTransaction) {
        vector_i8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_u16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_u16__ConstructTransaction) {
        vector_u16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_const_i8_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_i8_ptr__ConstructTransaction) {
        vector_const_i8_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_const_CompilationDependency_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_CompilationDependency_ptr__ConstructTransaction) {
        vector_const_CompilationDependency_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ObjectStatsEntry__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ObjectStatsEntry__ConstructTransaction) {
        vector_ObjectStatsEntry__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for SpaceStates__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceStates__ConstructTransaction) {
        SpaceStates__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BasePage_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BasePage_ptr__ConstructTransaction) {
        vector_BasePage_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_f64__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f64__ConstructTransaction) {
        vector_f64__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_f32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f32__ConstructTransaction) {
        vector_f32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MeasureUnit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MeasureUnit__ConstructTransaction) {
        vector_MeasureUnit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_UnicodeString__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UnicodeString__ConstructTransaction) {
        vector_UnicodeString__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32__ConstructTransaction) {
        vector_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_isize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_isize__ConstructTransaction) {
        vector_isize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_JsType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JsType__ConstructTransaction) {
        vector_JsType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_i16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i16__ConstructTransaction) {
        vector_i16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e9c6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e9c6__ConstructTransaction) {
        vector_e9c6__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_87f0__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_87f0__ConstructTransaction) {
        vector_87f0__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_csub_match__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_csub_match__ConstructTransaction) {
        vector_csub_match__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_i32_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_i32_i32__ConstructTransaction) {
        vector_pair_i32_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_span_const_u8_span_const_u8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_span_const_u8_span_const_u8__ConstructTransaction) {
        vector_pair_span_const_u8_span_const_u8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_3d19__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3d19__ConstructTransaction) {
        vector_3d19__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_span_const_u8_member__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_span_const_u8_member__ConstructTransaction) {
        vector_pair_span_const_u8_member__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_u32_u32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_u32__ConstructTransaction) {
        vector_pair_u32_u32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_usize_const_i8_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_usize_const_i8_ptr__ConstructTransaction) {
        vector_pair_usize_const_i8_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_1435__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1435__ConstructTransaction) {
        vector_1435__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_VariableProxy_ptr_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_VariableProxy_ptr_i32__ConstructTransaction) {
        vector_pair_VariableProxy_ptr_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_fn_void_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_fn_void_ptr__ConstructTransaction) {
        vector_pair_fn_void_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_shared_ptr_Global_Value__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_Global_Value__ConstructTransaction) {
        vector_shared_ptr_Global_Value__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_shared_ptr_StackFrame__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_StackFrame__ConstructTransaction) {
        vector_shared_ptr_StackFrame__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ssub_match__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ssub_match__ConstructTransaction) {
        vector_ssub_match__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_string_view__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string_view__ConstructTransaction) {
        vector_string_view__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_c426__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c426__ConstructTransaction) {
        vector_c426__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_a11f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a11f__ConstructTransaction) {
        vector_a11f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_unique_ptr_Task__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Task__ConstructTransaction) {
        vector_unique_ptr_Task__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_unique_ptr_TraceBufferChunk__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_TraceBufferChunk__ConstructTransaction) {
        vector_unique_ptr_TraceBufferChunk__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_unique_ptr_Inspectable__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Inspectable__ConstructTransaction) {
        vector_unique_ptr_Inspectable__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_aa30__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_aa30__ConstructTransaction) {
        vector_aa30__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_u8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_u8__ConstructTransaction) {
        vector_vector_u8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_u16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_u16__ConstructTransaction) {
        vector_vector_u16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_Node_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Node_ptr__ConstructTransaction) {
        vector_vector_Node_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_ValueType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_ValueType__ConstructTransaction) {
        vector_vector_ValueType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Allocation__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Allocation__ConstructTransaction) {
        vector_Allocation__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Sample__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Sample__ConstructTransaction) {
        vector_Sample__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CpuProfileDeoptFrame__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CpuProfileDeoptFrame__ConstructTransaction) {
        vector_CpuProfileDeoptFrame__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LineTick__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LineTick__ConstructTransaction) {
        vector_LineTick__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_AddressRegion__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AddressRegion__ConstructTransaction) {
        vector_AddressRegion__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_1b58__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1b58__ConstructTransaction) {
        vector_1b58__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SmallVector_OpIndex_2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SmallVector_OpIndex_2__ConstructTransaction) {
        vector_SmallVector_OpIndex_2__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_JSDispatchHandle__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JSDispatchHandle__ConstructTransaction) {
        vector_JSDispatchHandle__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_UniqueArray_i8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UniqueArray_i8__ConstructTransaction) {
        vector_UniqueArray_i8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PatternItem__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PatternItem__ConstructTransaction) {
        vector_PatternItem__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PatternMap__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PatternMap__ConstructTransaction) {
        vector_PatternMap__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for ProfileStackTrace__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileStackTrace__ConstructTransaction) {
        ProfileStackTrace__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CoverageBlock__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CoverageBlock__ConstructTransaction) {
        vector_CoverageBlock__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DeoptimizationLiteral__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DeoptimizationLiteral__ConstructTransaction) {
        vector_DeoptimizationLiteral__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_d3c3__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_d3c3__ConstructTransaction) {
        vector_d3c3__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DirectHandleUnchecked_Object__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DirectHandleUnchecked_Object__ConstructTransaction) {
        vector_DirectHandleUnchecked_Object__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_bd4b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_bd4b__ConstructTransaction) {
        vector_bd4b__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_0769__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_0769__ConstructTransaction) {
        vector_0769__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BuiltinLookupEntry__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinLookupEntry__ConstructTransaction) {
        vector_BuiltinLookupEntry__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LayoutDescription__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LayoutDescription__ConstructTransaction) {
        vector_LayoutDescription__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Flag__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Flag__ConstructTransaction) {
        vector_Flag__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FunctionLiteral_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FunctionLiteral_ptr__ConstructTransaction) {
        vector_FunctionLiteral_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr__ConstructTransaction_d402d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr__ConstructTransaction_d402d) {
        __Cr_vector_Node_ptr__ConstructTransaction_d402d::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Handle_Object__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Object__ConstructTransaction) {
        vector_Handle_Object__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_HeapGraphEdge_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapGraphEdge_ptr__ConstructTransaction) {
        vector_HeapGraphEdge_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ICInfo__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ICInfo__ConstructTransaction) {
        vector_ICInfo__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LocalUnchecked_Message__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LocalUnchecked_Message__ConstructTransaction) {
        vector_LocalUnchecked_Message__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LocalUnchecked_Module__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LocalUnchecked_Module__ConstructTransaction) {
        vector_LocalUnchecked_Module__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LocalUnchecked_Value__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LocalUnchecked_Value__ConstructTransaction) {
        vector_LocalUnchecked_Value__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PooledVirtualMemory__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PooledVirtualMemory__ConstructTransaction) {
        vector_PooledVirtualMemory__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MutablePage_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MutablePage_ptr__ConstructTransaction) {
        vector_MutablePage_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for PinnedObjects__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PinnedObjects__ConstructTransaction) {
        PinnedObjects__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PooledPage__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PooledPage__ConstructTransaction) {
        vector_PooledPage__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PropertyDescriptor__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PropertyDescriptor__ConstructTransaction) {
        vector_PropertyDescriptor__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ReadOnlyPage_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ReadOnlyPage_ptr__ConstructTransaction) {
        vector_ReadOnlyPage_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SerializeEmbedderFieldsCallback__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SerializeEmbedderFieldsCallback__ConstructTransaction) {
        vector_SerializeEmbedderFieldsCallback__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Tagged_Context__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_Context__ConstructTransaction) {
        vector_Tagged_Context__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Tagged_HeapObject__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_HeapObject__ConstructTransaction) {
        vector_Tagged_HeapObject__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TaggedImpl_1_usize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TaggedImpl_1_usize__ConstructTransaction) {
        vector_TaggedImpl_1_usize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TracedNodeBlock_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TracedNodeBlock_ptr__ConstructTransaction) {
        vector_TracedNodeBlock_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_iterator__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_iterator__ConstructTransaction) {
        vector_iterator__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CaseInfo__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CaseInfo__ConstructTransaction) {
        vector_CaseInfo__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr__ConstructTransaction_2f7b8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr__ConstructTransaction_2f7b8) {
        __Cr_vector_Node_ptr__ConstructTransaction_2f7b8::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Type__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Type__ConstructTransaction) {
        vector_Type__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BasicBlock_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BasicBlock_ptr__ConstructTransaction) {
        vector_BasicBlock_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Variable_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Variable_ptr__ConstructTransaction) {
        vector_Variable_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_NameMap__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NameMap__ConstructTransaction) {
        vector_NameMap__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CanonicalTypeIndex__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CanonicalTypeIndex__ConstructTransaction) {
        vector_CanonicalTypeIndex__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CachedDebuggingCode__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CachedDebuggingCode__ConstructTransaction) {
        vector_CachedDebuggingCode__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Value__ConstructTransaction_2e38d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Value__ConstructTransaction_2e38d) {
        __Cr_vector_Value__ConstructTransaction_2e38d::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DeserializationUnit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DeserializationUnit__ConstructTransaction) {
        vector_DeserializationUnit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LiftoffVarState__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LiftoffVarState__ConstructTransaction) {
        vector_LiftoffVarState__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ModuleTypeIndex__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ModuleTypeIndex__ConstructTransaction) {
        vector_ModuleTypeIndex__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TypeDefinition__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeDefinition__ConstructTransaction) {
        vector_TypeDefinition__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_UnpublishedWasmCode__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UnpublishedWasmCode__ConstructTransaction) {
        vector_UnpublishedWasmCode__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ValueType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ValueType__ConstructTransaction) {
        vector_ValueType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmCode_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCode_ptr__ConstructTransaction) {
        vector_WasmCode_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmCompilationUnit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCompilationUnit__ConstructTransaction) {
        vector_WasmCompilationUnit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmExport__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmExport__ConstructTransaction) {
        vector_WasmExport__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmFunction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmFunction__ConstructTransaction) {
        vector_WasmFunction__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmMemory__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmMemory__ConstructTransaction) {
        vector_WasmMemory__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WireBytesRef__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WireBytesRef__ConstructTransaction) {
        vector_WireBytesRef__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DisassemblyChunk__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DisassemblyChunk__ConstructTransaction) {
        vector_DisassemblyChunk__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_String16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_String16__ConstructTransaction) {
        vector_String16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_fn__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_fn__ConstructTransaction) {
        vector_fn__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_void_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_void_ptr__ConstructTransaction) {
        vector_void_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_pair_usize_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_bf228(this: *mut Self, __n: usize) {
        let mut tx = vector_pair_usize_const_i8_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const pair<usize, *const i8> != new_end {
            allocator_traits::<allocator_pair_usize_const_i8_ptr>::construct_pair_usize_const_i8_ptr_0(
                *__vector_layout_7752::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_caa4e(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_bf228(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __split_buffer_3058);
                __split_buffer_3058::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_7752::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_3058::__Cr___construct_at_end_usize_af841(v, __new_size.wrapping_sub(current_size));
                __vector_layout_7752::__Cr___relocate_T_1d32f::<__split_buffer_3058>(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_7752::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_63887(this: *mut Self, __n: usize) {
        let mut tx = vector_pair_VariableProxy_ptr_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const pair<*mut VariableProxy, i32> != new_end {
            allocator_traits::<allocator_pair_VariableProxy_ptr_i32>::construct_pair_VariableProxy_ptr_i32_0(
                *__vector_layout_afb2::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_a52bd(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_63887(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __split_buffer_6c13);
                __split_buffer_6c13::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_afb2::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_6c13::__Cr___construct_at_end_usize_cc52b(v, __new_size.wrapping_sub(current_size));
                __vector_layout_afb2::__Cr___relocate_T_1d32f::<__split_buffer_6c13>(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_afb2::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_ssub_match {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_a75a4(this: *mut Self, __n: usize) {
        let mut tx = vector_ssub_match__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const sub_match<__wrap_iter<*const i8>> != new_end {
            allocator_traits::<allocator_ssub_match>::construct_ssub_match_0(
                *__vector_layout_ssub_match_allocator_ssub_match::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_31058(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_a75a4(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __split_buffer_ssub_match_35cc);
                __split_buffer_ssub_match_35cc::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_ssub_match_allocator_ssub_match::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_ssub_match_35cc::__Cr___construct_at_end_usize_0c8d0(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_ssub_match_allocator_ssub_match::__Cr___relocate_T_f0ad9(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_ssub_match_allocator_ssub_match::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_CoverageBlock {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_864df(this: *mut Self, __n: usize) {
        let mut tx = vector_CoverageBlock__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const CoverageBlock != new_end {
            allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_0(
                *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref_i32_ref_i32_ref(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: i32,
    ) -> *mut CoverageBlock {
        rt::local!(v, __Cr___split_buffer_03b59<CoverageBlock>);
        __Cr___split_buffer_03b59::<CoverageBlock>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_794f::end(v as *mut __split_buffer_size_layout_794f);
        allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_0f97(
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_794f::__set_sentinel(v as *mut __split_buffer_size_layout_794f, end);
        __vector_layout_CoverageBlock_ddf2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<CoverageBlock>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_u32_u32_ref(
        this: *mut Self,
        __args: u32,
        __args_2: u32,
        __args_3: u32,
    ) -> *mut CoverageBlock {
        rt::local!(v, __Cr___split_buffer_03b59<CoverageBlock>);
        __Cr___split_buffer_03b59::<CoverageBlock>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_794f::end(v as *mut __split_buffer_size_layout_794f);
        allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_u32_u32_u32_ref_0(
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_794f::__set_sentinel(v as *mut __split_buffer_size_layout_794f, end);
        __vector_layout_CoverageBlock_ddf2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<CoverageBlock>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_i32_ref_i32_ref(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: i32,
    ) -> *mut CoverageBlock {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_0f97(
                *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_CoverageBlock_ddf2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref_i32_ref_i32_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_u32_u32_u32_ref(
        this: *mut Self,
        __args: u32,
        __args_2: u32,
        __args_3: u32,
    ) -> *mut CoverageBlock {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageBlock>>::construct_CoverageBlock_u32_u32_u32_ref_0(
                *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_CoverageBlock_ddf2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_u32_u32_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_92f40(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_864df(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<CoverageBlock>);
                __Cr___split_buffer_03b59::<CoverageBlock>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<CoverageBlock>::__Cr___construct_at_end_usize_eadb8(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_CoverageBlock_ddf2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<CoverageBlock>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_CoverageBlock_ddf2::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f8a2f(this: *mut Self, __n: usize) {
        let mut tx = vector_Handle_Object__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const Handle<Object> != new_end {
            allocator_traits_allocator_Handle_Object::construct_Handle_Object_0(
                *__vector_layout_Handle_Object_091b::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_ae38b(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_f8a2f(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<Handle<Object>>);
                __Cr___split_buffer_03b59::<Handle<Object>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_Handle_Object_091b::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<Handle<Object>>::__Cr___construct_at_end_usize_80ad2(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_Handle_Object_091b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Handle<Object>>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_Handle_Object_091b::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_80974(this: *mut Self, __n: usize) {
        let mut tx = vector_TaggedImpl_1_usize__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const TaggedImpl<1, usize> != new_end {
            allocator_traits::<allocator_TaggedImpl_1_usize>::construct_TaggedImpl_1_usize_0(
                *__vector_layout_bd08::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_baa5e(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_80974(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __split_buffer_c23f);
                __split_buffer_c23f::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_bd08::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_c23f::__Cr___construct_at_end_usize_ee57e(v, __new_size.wrapping_sub(current_size));
                __vector_layout_bd08::__Cr___relocate_T_1d32f::<__split_buffer_c23f>(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_bd08::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl __Cr_vector_Value_ee7f6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f9284(this: *mut Self, __n: usize) {
        let mut tx = __Cr_vector_Value__ConstructTransaction_2e38d::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DebugSideTable_Entry_Value != new_end {
            allocator_traits::<allocator<DebugSideTable_Entry_Value>>::construct_Value_0(
                *__Cr___vector_layout_Value_allocator_Value_a21db::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_bf280(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_f9284(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DebugSideTable_Entry_Value>);
                __Cr___split_buffer_03b59::<DebugSideTable_Entry_Value>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__Cr___vector_layout_Value_allocator_Value_a21db::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DebugSideTable_Entry_Value>::__Cr___construct_at_end_usize_294ba(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __Cr___vector_layout_Value_allocator_Value_a21db::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<DebugSideTable_Entry_Value>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __Cr___vector_layout_Value_allocator_Value_a21db::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_36093(this: *mut Self, __n: usize) {
        let mut tx = vector_TypeDefinition__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const TypeDefinition != new_end {
            allocator_traits::<allocator<TypeDefinition>>::construct_TypeDefinition_0(
                *__vector_layout_TypeDefinition_c199::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_7daa4(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_36093(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<TypeDefinition>);
                __Cr___split_buffer_03b59::<TypeDefinition>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_TypeDefinition_c199::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<TypeDefinition>::__Cr___construct_at_end_usize_e0d49(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_TypeDefinition_c199::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<TypeDefinition>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_TypeDefinition_c199::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_ValueType {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_184d9(this: *mut Self, __n: usize) {
        let mut tx = vector_ValueType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const ValueType != new_end {
            allocator_traits::<allocator<ValueType>>::construct_ValueType_0(
                *__vector_layout_ValueType_allocator_ValueType::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_4351d(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_184d9(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<ValueType>);
                __Cr___split_buffer_03b59::<ValueType>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_ValueType_allocator_ValueType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<ValueType>::__Cr___construct_at_end_usize_920d8(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_ValueType_allocator_ValueType::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<ValueType>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_ValueType_allocator_ValueType::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_WasmFunction {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_52ac9(this: *mut Self, __n: usize) {
        let mut tx = vector_WasmFunction__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const WasmFunction != new_end {
            allocator_traits::<allocator<WasmFunction>>::construct_WasmFunction_0(
                *__vector_layout_WasmFunction_c549::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_b2c45(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_52ac9(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<WasmFunction>);
                __Cr___split_buffer_03b59::<WasmFunction>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_WasmFunction_c549::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<WasmFunction>::__Cr___construct_at_end_usize_ae20d(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_WasmFunction_c549::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmFunction>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_WasmFunction_c549::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_WasmMemory {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_420e4(this: *mut Self, __n: usize) {
        let mut tx = vector_WasmMemory__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const WasmMemory != new_end {
            allocator_traits::<allocator<WasmMemory>>::construct_WasmMemory_0(
                *__vector_layout_WasmMemory_allocator_WasmMemory::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_9262b(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_420e4(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<WasmMemory>);
                __Cr___split_buffer_03b59::<WasmMemory>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_WasmMemory_allocator_WasmMemory::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<WasmMemory>::__Cr___construct_at_end_usize_8e7f2(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_WasmMemory_allocator_WasmMemory::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<WasmMemory>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_WasmMemory_allocator_WasmMemory::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_WireBytesRef {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ca52e(this: *mut Self, __n: usize) {
        let mut tx = vector_WireBytesRef__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const WireBytesRef != new_end {
            allocator_traits::<allocator<WireBytesRef>>::construct_WireBytesRef_0(
                *__vector_layout_WireBytesRef_fe5a::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_7a606(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_ca52e(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<WireBytesRef>);
                __Cr___split_buffer_03b59::<WireBytesRef>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_WireBytesRef_fe5a::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<WireBytesRef>::__Cr___construct_at_end_usize_72d60(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_WireBytesRef_fe5a::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WireBytesRef>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_WireBytesRef_fe5a::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_pair_usize_usize {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_u32_ref(
        this: *mut Self,
        __args: usize,
        __args_2: u32,
    ) -> *mut pair<usize, usize> {
        rt::local!(v, __split_buffer_pair_usize_usize_1f82);
        __split_buffer_pair_usize_usize_1f82::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_usize_usize_8f97::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5824::end(v as *mut __split_buffer_size_layout_5824);
        allocator_traits::<allocator_pair_usize_usize>::construct_pair_usize_usize_dc97(
            *__vector_layout_pair_usize_usize_8f97::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_5824::__set_sentinel(v as *mut __split_buffer_size_layout_5824, end);
        __vector_layout_pair_usize_usize_8f97::__Cr___relocate_T_1d32f::<__split_buffer_pair_usize_usize_1f82>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_u32_ref(
        this: *mut Self,
        __args: usize,
        __args_2: u32,
    ) -> *mut pair<usize, usize> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_pair_usize_usize>::construct_pair_usize_usize_dc97(
                *__vector_layout_pair_usize_usize_8f97::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_usize_usize_8f97::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_pair_usize_usize_8f97::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_u32_ref(this, __args, __args_2);
        }
        __vector_layout_pair_usize_usize_8f97::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_shared_ptr_AsyncStackTrace {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_83525(this: *mut Self) -> *mut shared_ptr<AsyncStackTrace> {
        rt::local!(v, __Cr___split_buffer_03b59<shared_ptr<AsyncStackTrace>>);
        __Cr___split_buffer_03b59::<shared_ptr<AsyncStackTrace>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_2b9a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a9b6::end(v as *mut __split_buffer_size_layout_a9b6);
        allocator_traits_4793::__Cr_construct_T_T_361_25b87(
            *__vector_layout_2b9a::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_a9b6::__set_sentinel(v as *mut __split_buffer_size_layout_a9b6, end);
        __vector_layout_2b9a::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<shared_ptr<AsyncStackTrace>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_4a970(this: *mut Self) -> *mut shared_ptr<AsyncStackTrace> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_4793::__Cr_construct_T_T_361_25b87(
                *__vector_layout_2b9a::__alloc(&raw mut (*this).__layout_),
                __vector_layout_2b9a::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_2b9a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_83525(this);
        }
        __vector_layout_2b9a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_string_view {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1060_94393(
        this: *mut Self,
        __args: *const i8,
        __args_2: usize,
    ) -> *mut basic_string_view<i8, char_traits_i8> {
        rt::local!(v, __split_buffer_string_view_d355);
        __split_buffer_string_view_d355::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_e771_0e771::end(v as *mut __Cr___split_buffer_size_layout_e771_0e771);
        allocator_traits::<allocator_string_view>::construct_string_view_const_i8_ptr_usize_0(
            *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_e771_0e771::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_e771_0e771,
            end,
        );
        __vector_layout_string_view_eb05::__Cr___relocate_T_1d32f::<__split_buffer_string_view_d355>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1091_91f09(
        this: *mut Self,
        __args: *const i8,
        __args_2: usize,
    ) -> *mut basic_string_view<i8, char_traits_i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_string_view>::construct_string_view_const_i8_ptr_usize_0(
                *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_view_eb05::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_string_view_eb05::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1060_94393(
                this, __args, __args_2,
            );
        }
        __vector_layout_string_view_eb05::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_Flag_ptr_Flag_ptr {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Flag_ptr_Flag_ptr(
        this: *mut Self,
        __args: *mut Flag,
        __args_2: *mut Flag,
    ) -> *mut tuple_Flag_ptr_Flag_ptr {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_Flag_ptr_Flag_ptr>);
        __Cr___split_buffer_03b59::<tuple_Flag_ptr_Flag_ptr>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3608::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_de2e::end(v as *mut __split_buffer_size_layout_de2e);
        allocator_traits::<allocator<tuple_Flag_ptr_Flag_ptr>>::construct_6db2(
            *__vector_layout_3608::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_de2e::__set_sentinel(v as *mut __split_buffer_size_layout_de2e, end);
        __vector_layout_3608::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<tuple_Flag_ptr_Flag_ptr>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Flag_ptr_Flag_ptr(
        this: *mut Self,
        __args: *mut Flag,
        __args_2: *mut Flag,
    ) -> *mut tuple_Flag_ptr_Flag_ptr {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_Flag_ptr_Flag_ptr>>::construct_6db2(
                *__vector_layout_3608::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3608::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3608::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Flag_ptr_Flag_ptr(this, __args, __args_2);
        }
        __vector_layout_3608::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_4946 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_b161(
        this: *mut Self,
        __args: Tagged_HeapObject,
        __args_2: SlotType,
        __args_3: usize,
    ) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_Tagged_HeapObject_SlotType_usize>);
        __Cr___split_buffer_03b59::<tuple_Tagged_HeapObject_SlotType_usize>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f8e9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4751::end(v as *mut __split_buffer_size_layout_4751);
        allocator_traits::<allocator<tuple_Tagged_HeapObject_SlotType_usize>>::construct_da88(
            *__vector_layout_f8e9::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_4751::__set_sentinel(v as *mut __split_buffer_size_layout_4751, end);
        __vector_layout_f8e9::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<tuple_Tagged_HeapObject_SlotType_usize>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_83fd(
        this: *mut Self,
        __args: Tagged_HeapObject,
        __args_2: SlotType,
        __args_3: usize,
    ) -> *mut tuple_Tagged_HeapObject_SlotType_usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_Tagged_HeapObject_SlotType_usize>>::construct_da88(
                *__vector_layout_f8e9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f8e9::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_f8e9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_b161(this, __args, __args_2, __args_3);
        }
        __vector_layout_f8e9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_HeapStatsUpdate {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_u32_ref_u32_ref(
        this: *mut Self,
        __args: u32,
        __args_2: u32,
        __args_3: u32,
    ) -> *mut HeapStatsUpdate {
        rt::local!(v, __Cr___split_buffer_03b59<HeapStatsUpdate>);
        __Cr___split_buffer_03b59::<HeapStatsUpdate>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_HeapStatsUpdate_86bd::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3820::end(v as *mut __split_buffer_size_layout_3820);
        allocator_traits::<allocator<HeapStatsUpdate>>::construct_HeapStatsUpdate_9488(
            *__vector_layout_HeapStatsUpdate_86bd::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_3820::__set_sentinel(v as *mut __split_buffer_size_layout_3820, end);
        __vector_layout_HeapStatsUpdate_86bd::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<HeapStatsUpdate>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_u32_ref_u32_ref(
        this: *mut Self,
        __args: u32,
        __args_2: u32,
        __args_3: u32,
    ) -> *mut HeapStatsUpdate {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<HeapStatsUpdate>>::construct_HeapStatsUpdate_9488(
                *__vector_layout_HeapStatsUpdate_86bd::__alloc(&raw mut (*this).__layout_),
                __vector_layout_HeapStatsUpdate_86bd::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_HeapStatsUpdate_86bd::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_u32_ref_u32_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_HeapStatsUpdate_86bd::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_AddressRegion {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_usize_ref(
        this: *mut Self,
        __args: usize,
        __args_2: usize,
    ) -> *mut AddressRegion {
        rt::local!(v, __Cr___split_buffer_03b59<AddressRegion>);
        __Cr___split_buffer_03b59::<AddressRegion>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_AddressRegion_f771::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_dbde::end(v as *mut __split_buffer_size_layout_dbde);
        allocator_traits::<allocator<AddressRegion>>::construct_AddressRegion_303a(
            *__vector_layout_AddressRegion_f771::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_dbde::__set_sentinel(v as *mut __split_buffer_size_layout_dbde, end);
        __vector_layout_AddressRegion_f771::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<AddressRegion>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_usize_ref(
        this: *mut Self,
        __args: usize,
        __args_2: usize,
    ) -> *mut AddressRegion {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<AddressRegion>>::construct_AddressRegion_303a(
                *__vector_layout_AddressRegion_f771::__alloc(&raw mut (*this).__layout_),
                __vector_layout_AddressRegion_f771::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_AddressRegion_f771::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_usize_ref(this, __args, __args_2);
        }
        __vector_layout_AddressRegion_f771::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_BreakLocation_10815 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_i32_BreakLocationType(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: BreakLocationType,
    ) -> *mut BreakLocation {
        rt::local!(v, __Cr___split_buffer_03b59<BreakLocation>);
        __Cr___split_buffer_03b59::<BreakLocation>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7626::end(v as *mut __split_buffer_size_layout_7626);
        allocator_traits::<allocator<BreakLocation>>::construct_BreakLocation_ea1f(
            *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_7626::__set_sentinel(v as *mut __split_buffer_size_layout_7626, end);
        __vector_layout_BreakLocation_c8ca::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<BreakLocation>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_u32_ref_BreakLocationType(
        this: *mut Self,
        __args: i32,
        __args_2: u32,
        __args_3: BreakLocationType,
    ) -> *mut BreakLocation {
        rt::local!(v, __Cr___split_buffer_03b59<BreakLocation>);
        __Cr___split_buffer_03b59::<BreakLocation>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7626::end(v as *mut __split_buffer_size_layout_7626);
        allocator_traits::<allocator<BreakLocation>>::construct_BreakLocation_4ca8(
            *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_7626::__set_sentinel(v as *mut __split_buffer_size_layout_7626, end);
        __vector_layout_BreakLocation_c8ca::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<BreakLocation>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_i32_BreakLocationType(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: BreakLocationType,
    ) -> *mut BreakLocation {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BreakLocation>>::construct_BreakLocation_ea1f(
                *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BreakLocation_c8ca::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_BreakLocation_c8ca::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_i32_BreakLocationType(this, __args, __args_2, __args_3);
        }
        __vector_layout_BreakLocation_c8ca::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_i32_u32_ref_BreakLocationType(
        this: *mut Self,
        __args: i32,
        __args_2: u32,
        __args_3: BreakLocationType,
    ) -> *mut BreakLocation {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BreakLocation>>::construct_BreakLocation_4ca8(
                *__vector_layout_BreakLocation_c8ca::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BreakLocation_c8ca::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_BreakLocation_c8ca::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_u32_ref_BreakLocationType(this, __args, __args_2, __args_3);
        }
        __vector_layout_BreakLocation_c8ca::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SharedFunctionInfoAndCount {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Handle_SharedFunctionInfo_u32(
        this: *mut Self,
        __args: Handle<SharedFunctionInfo>,
        __args_2: u32,
    ) -> *mut SharedFunctionInfoAndCount {
        rt::local!(v, __Cr___split_buffer_03b59<SharedFunctionInfoAndCount>);
        __Cr___split_buffer_03b59::<SharedFunctionInfoAndCount>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b2e8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2bdd::end(v as *mut __split_buffer_size_layout_2bdd);
        allocator_traits::<allocator<SharedFunctionInfoAndCount>>::construct_3ff1(
            *__vector_layout_b2e8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_2bdd::__set_sentinel(v as *mut __split_buffer_size_layout_2bdd, end);
        __vector_layout_b2e8::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<SharedFunctionInfoAndCount>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_SharedFunctionInfo_u32(
        this: *mut Self,
        __args: Handle<SharedFunctionInfo>,
        __args_2: u32,
    ) -> *mut SharedFunctionInfoAndCount {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SharedFunctionInfoAndCount>>::construct_3ff1(
                *__vector_layout_b2e8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b2e8::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_b2e8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Handle_SharedFunctionInfo_u32(this, __args, __args_2);
        }
        __vector_layout_b2e8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EntrySourceLocation {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_i32_i32_ref_i32_ref_i32_ref(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: i32,
        __args_4: i32,
        __args_5: i32,
    ) -> *mut EntrySourceLocation {
        rt::local!(v, __Cr___split_buffer_03b59<EntrySourceLocation>);
        __Cr___split_buffer_03b59::<EntrySourceLocation>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b074::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b7f9::end(v as *mut __split_buffer_size_layout_b7f9);
        allocator_traits::<allocator<EntrySourceLocation>>::construct_4500(
            *__vector_layout_b074::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout_b7f9::__set_sentinel(v as *mut __split_buffer_size_layout_b7f9, end);
        __vector_layout_b074::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<EntrySourceLocation>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_i32_i32_ref_i32_ref_i32_ref(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: i32,
        __args_4: i32,
        __args_5: i32,
    ) -> *mut EntrySourceLocation {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EntrySourceLocation>>::construct_4500(
                *__vector_layout_b074::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b074::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
            );
            __vector_layout_b074::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_i32_i32_ref_i32_ref_i32_ref(
                this, __args, __args_2, __args_3, __args_4, __args_5,
            );
        }
        __vector_layout_b074::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl FinalizeUnoptimizedCompilationDataList {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_3b94(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) -> *mut FinalizeUnoptimizedCompilationData {
        rt::local!(v, __Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>);
        __Cr___split_buffer_03b59::<FinalizeUnoptimizedCompilationData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d167::end(v as *mut __split_buffer_size_layout_d167);
        allocator_traits::<allocator<FinalizeUnoptimizedCompilationData>>::construct_025d(
            *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout_d167::__set_sentinel(v as *mut __split_buffer_size_layout_d167, end);
        __vector_layout_4664::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_9457(
        this: *mut Self,
        __args: *mut LocalIsolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) -> *mut FinalizeUnoptimizedCompilationData {
        rt::local!(v, __Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>);
        __Cr___split_buffer_03b59::<FinalizeUnoptimizedCompilationData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d167::end(v as *mut __split_buffer_size_layout_d167);
        allocator_traits::<allocator<FinalizeUnoptimizedCompilationData>>::construct_3f04(
            *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout_d167::__set_sentinel(v as *mut __split_buffer_size_layout_d167, end);
        __vector_layout_4664::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_4da4(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) -> *mut FinalizeUnoptimizedCompilationData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<FinalizeUnoptimizedCompilationData>>::construct_025d(
                *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4664::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
            );
            __vector_layout_4664::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_3b94(this, __args, __args_2, __args_3, __args_4, __args_5);
        }
        __vector_layout_4664::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_dfbc(
        this: *mut Self,
        __args: *mut LocalIsolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: MaybeHandle<CoverageInfo>,
        __args_4: TimeDelta,
        __args_5: TimeDelta,
    ) -> *mut FinalizeUnoptimizedCompilationData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<FinalizeUnoptimizedCompilationData>>::construct_3f04(
                *__vector_layout_4664::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4664::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
            );
            __vector_layout_4664::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_9457(this, __args, __args_2, __args_3, __args_4, __args_5);
        }
        __vector_layout_4664::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_CallbackData_193c2 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_fn_ref_09a2(
        this: *mut Self,
        __args: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut crate::include::v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacks_CallbackData {
        rt::local!(v, __Cr___split_buffer_03b59<GCCallbacks_CallbackData>);
        __Cr___split_buffer_03b59::<GCCallbacks_CallbackData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CallbackData_8fed::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8191::end(v as *mut __split_buffer_size_layout_8191);
        allocator_traits::<allocator<GCCallbacks_CallbackData>>::construct_CallbackData_c405(
            *__vector_layout_CallbackData_8fed::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout_8191::__set_sentinel(v as *mut __split_buffer_size_layout_8191, end);
        __vector_layout_CallbackData_8fed::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<GCCallbacks_CallbackData>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn_ref_5c56(
        this: *mut Self,
        __args: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut crate::include::v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacks_CallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacks_CallbackData>>::construct_CallbackData_c405(
                *__vector_layout_CallbackData_8fed::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CallbackData_8fed::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout_CallbackData_8fed::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_fn_ref_09a2(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout_CallbackData_8fed::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_CallbackData_bed9e {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_fn_ref_void_ptr_ref_GCType_ref(
        this: *mut Self,
        __args: Option<unsafe fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepoint_GCType,
    ) -> *mut GCCallbacksInSafepoint_CallbackData {
        rt::local!(v, __Cr___split_buffer_03b59<GCCallbacksInSafepoint_CallbackData>);
        __Cr___split_buffer_03b59::<GCCallbacksInSafepoint_CallbackData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CallbackData_2651::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_75ed::end(v as *mut __split_buffer_size_layout_75ed);
        allocator_traits::<allocator<GCCallbacksInSafepoint_CallbackData>>::construct_CallbackData_c551(
            *__vector_layout_CallbackData_2651::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_75ed::__set_sentinel(v as *mut __split_buffer_size_layout_75ed, end);
        __vector_layout_CallbackData_2651::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<GCCallbacksInSafepoint_CallbackData>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn_ref_void_ptr_ref_GCType_ref(
        this: *mut Self,
        __args: Option<unsafe fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepoint_GCType,
    ) -> *mut GCCallbacksInSafepoint_CallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacksInSafepoint_CallbackData>>::construct_CallbackData_c551(
                *__vector_layout_CallbackData_2651::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CallbackData_2651::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_CallbackData_2651::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_fn_ref_void_ptr_ref_GCType_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_CallbackData_2651::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Handle_BytecodeArray {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_a2a4(
        this: *mut Self,
        __args: internal_Tagged_c3d49<BytecodeArray>,
        __args_2: *mut LocalHeap,
    ) -> *mut Handle<BytecodeArray> {
        rt::local!(v, __Cr___split_buffer_03b59<Handle<BytecodeArray>>);
        __Cr___split_buffer_03b59::<Handle<BytecodeArray>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_90be::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_acc6::end(v as *mut __split_buffer_size_layout_acc6);
        allocator_traits_allocator_Handle_BytecodeArray::construct_81e0(
            *__vector_layout_90be::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_acc6::__set_sentinel(v as *mut __split_buffer_size_layout_acc6, end);
        __vector_layout_90be::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Handle<BytecodeArray>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_f4af(
        this: *mut Self,
        __args: internal_Tagged_c3d49<BytecodeArray>,
        __args_2: *mut LocalHeap,
    ) -> *mut Handle<BytecodeArray> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_Handle_BytecodeArray::construct_81e0(
                *__vector_layout_90be::__alloc(&raw mut (*this).__layout_),
                __vector_layout_90be::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_90be::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_a2a4(this, __args, __args_2);
        }
        __vector_layout_90be::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EntryInfo {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_usize_ref_i32_bool(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> *mut HeapObjectsMap_EntryInfo {
        rt::local!(v, __Cr___split_buffer_03b59<HeapObjectsMap_EntryInfo>);
        __Cr___split_buffer_03b59::<HeapObjectsMap_EntryInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EntryInfo_allocator_EntryInfo::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4952::end(v as *mut __split_buffer_size_layout_4952);
        allocator_traits::<allocator<HeapObjectsMap_EntryInfo>>::construct_EntryInfo_i32_ee4a(
            *__vector_layout_EntryInfo_allocator_EntryInfo::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout_4952::__set_sentinel(v as *mut __split_buffer_size_layout_4952, end);
        __vector_layout_EntryInfo_allocator_EntryInfo::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<HeapObjectsMap_EntryInfo>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_usize_ref_i32_bool(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> *mut HeapObjectsMap_EntryInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<HeapObjectsMap_EntryInfo>>::construct_EntryInfo_i32_ee4a(
                *__vector_layout_EntryInfo_allocator_EntryInfo::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EntryInfo_allocator_EntryInfo::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout_EntryInfo_allocator_EntryInfo::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_usize_ref_i32_bool(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout_EntryInfo_allocator_EntryInfo::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TimeInterval {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_u32_ref_1060(
        this: *mut Self,
        __args: u32,
    ) -> *mut HeapObjectsMap_TimeInterval {
        rt::local!(v, __Cr___split_buffer_03b59<HeapObjectsMap_TimeInterval>);
        __Cr___split_buffer_03b59::<HeapObjectsMap_TimeInterval>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TimeInterval_b44d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2954::end(v as *mut __split_buffer_size_layout_2954);
        allocator_traits::<allocator<HeapObjectsMap_TimeInterval>>::construct_TimeInterval_u32_ref_0(
            *__vector_layout_TimeInterval_b44d::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2954::__set_sentinel(v as *mut __split_buffer_size_layout_2954, end);
        __vector_layout_TimeInterval_b44d::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<HeapObjectsMap_TimeInterval>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32_ref_1091(this: *mut Self, __args: u32) -> *mut HeapObjectsMap_TimeInterval {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<HeapObjectsMap_TimeInterval>>::construct_TimeInterval_u32_ref_0(
                *__vector_layout_TimeInterval_b44d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TimeInterval_b44d::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TimeInterval_b44d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_u32_ref_1060(this, __args);
        }
        __vector_layout_TimeInterval_b44d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_JumpTableInfoEntry {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_i32_ref(
        this: *mut Self,
        __args: u32,
        __args_2: i32,
    ) -> *mut JumpTableInfoEntry {
        rt::local!(v, __Cr___split_buffer_03b59<JumpTableInfoEntry>);
        __Cr___split_buffer_03b59::<JumpTableInfoEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5184::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_df0a::end(v as *mut __split_buffer_size_layout_df0a);
        allocator_traits::<allocator<JumpTableInfoEntry>>::construct_014e(
            *__vector_layout_5184::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_df0a::__set_sentinel(v as *mut __split_buffer_size_layout_df0a, end);
        __vector_layout_5184::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<JumpTableInfoEntry>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_i32_ref(this: *mut Self, __args: u32, __args_2: i32) -> *mut JumpTableInfoEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<JumpTableInfoEntry>>::construct_014e(
                *__vector_layout_5184::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5184::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_5184::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_i32_ref(this, __args, __args_2);
        }
        __vector_layout_5184::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ExternalPointerRegistryEntry {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_usize_ExternalPointerTag(
        this: *mut Self,
        __args: u32,
        __args_2: usize,
        __args_3: ExternalPointerTag,
    ) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
        rt::local!(v, __Cr___split_buffer_03b59<ReadOnlyArtifacts_ExternalPointerRegistryEntry>);
        __Cr___split_buffer_03b59::<ReadOnlyArtifacts_ExternalPointerRegistryEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_10aa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3d75::end(v as *mut __split_buffer_size_layout_3d75);
        allocator_traits::<allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>>::construct_b5bc(
            *__vector_layout_10aa::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_3d75::__set_sentinel(v as *mut __split_buffer_size_layout_3d75, end);
        __vector_layout_10aa::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_usize_ExternalPointerTag(
        this: *mut Self,
        __args: u32,
        __args_2: usize,
        __args_3: ExternalPointerTag,
    ) -> *mut ReadOnlyArtifacts_ExternalPointerRegistryEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>>::construct_b5bc(
                *__vector_layout_10aa::__alloc(&raw mut (*this).__layout_),
                __vector_layout_10aa::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_10aa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_usize_ExternalPointerTag(this, __args, __args_2, __args_3);
        }
        __vector_layout_10aa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TrustedPointerRegistryEntry {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_usize_e4c3(
        this: *mut Self,
        __args: u32,
        __args_2: usize,
        __args_3: TrustedPointerTag,
    ) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
        rt::local!(v, __Cr___split_buffer_03b59<ReadOnlyArtifacts_TrustedPointerRegistryEntry>);
        __Cr___split_buffer_03b59::<ReadOnlyArtifacts_TrustedPointerRegistryEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_c757::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c979::end(v as *mut __split_buffer_size_layout_c979);
        allocator_traits::<allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>>::construct_7393(
            *__vector_layout_c757::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_c979::__set_sentinel(v as *mut __split_buffer_size_layout_c979, end);
        __vector_layout_c757::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_usize_a6fe(
        this: *mut Self,
        __args: u32,
        __args_2: usize,
        __args_3: TrustedPointerTag,
    ) -> *mut ReadOnlyArtifacts_TrustedPointerRegistryEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>>::construct_7393(
                *__vector_layout_c757::__alloc(&raw mut (*this).__layout_),
                __vector_layout_c757::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_c757::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_usize_e4c3(this, __args, __args_2, __args_3);
        }
        __vector_layout_c757::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Stream {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_d5a6(
        this: *mut Self,
        __args: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_2: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_3: CompactibleExternalEntityTable_d881_CompactionResult,
    ) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
        rt::local!(v, __Cr___split_buffer_03b59<SegmentsIterator_Segment_CompactionResult_Stream>);
        __Cr___split_buffer_03b59::<SegmentsIterator_Segment_CompactionResult_Stream>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Stream_allocator_Stream::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_44d4::end(v as *mut __split_buffer_size_layout_44d4);
        allocator_traits::<allocator<SegmentsIterator_Segment_CompactionResult_Stream>>::construct_Stream_8709(
            *__vector_layout_Stream_allocator_Stream::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_44d4::__set_sentinel(v as *mut __split_buffer_size_layout_44d4, end);
        __vector_layout_Stream_allocator_Stream::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<SegmentsIterator_Segment_CompactionResult_Stream>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_4414(
        this: *mut Self,
        __args: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_2: reverse_iterator<__tree_const_iterator_Segment_007c>,
        __args_3: CompactibleExternalEntityTable_d881_CompactionResult,
    ) -> *mut SegmentsIterator_Segment_CompactionResult_Stream {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SegmentsIterator_Segment_CompactionResult_Stream>>::construct_Stream_8709(
                *__vector_layout_Stream_allocator_Stream::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Stream_allocator_Stream::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_Stream_allocator_Stream::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_d5a6(this, __args, __args_2, __args_3);
        }
        __vector_layout_Stream_allocator_Stream::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SerializableContext {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ptr_7053(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut SerializeEmbedderFieldsCallback,
    ) -> *mut SnapshotCreatorImpl_SerializableContext {
        rt::local!(v, __Cr___split_buffer_03b59<SnapshotCreatorImpl_SerializableContext>);
        __Cr___split_buffer_03b59::<SnapshotCreatorImpl_SerializableContext>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_68ef::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4fec::end(v as *mut __split_buffer_size_layout_4fec);
        allocator_traits::<allocator<SnapshotCreatorImpl_SerializableContext>>::construct_38be(
            *__vector_layout_68ef::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_4fec::__set_sentinel(v as *mut __split_buffer_size_layout_4fec, end);
        __vector_layout_68ef::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<SnapshotCreatorImpl_SerializableContext>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ptr_bc11(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut SerializeEmbedderFieldsCallback,
    ) -> *mut SnapshotCreatorImpl_SerializableContext {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SnapshotCreatorImpl_SerializableContext>>::construct_38be(
                *__vector_layout_68ef::__alloc(&raw mut (*this).__layout_),
                __vector_layout_68ef::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_68ef::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ptr_7053(this, __args, __args_2);
        }
        __vector_layout_68ef::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ConcurrentMajorSweeper {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_Sweeper_ptr_ref_Sweeper_ptr_ref_1060_d9244(
        this: *mut Self,
        __args: *mut Sweeper,
    ) -> *mut Sweeper_ConcurrentMajorSweeper {
        rt::local!(v, __Cr___split_buffer_03b59<Sweeper_ConcurrentMajorSweeper>);
        __Cr___split_buffer_03b59::<Sweeper_ConcurrentMajorSweeper>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fe6c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7f32::end(v as *mut __split_buffer_size_layout_7f32);
        allocator_traits::<allocator<Sweeper_ConcurrentMajorSweeper>>::construct_271d(
            *__vector_layout_fe6c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7f32::__set_sentinel(v as *mut __split_buffer_size_layout_7f32, end);
        __vector_layout_fe6c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Sweeper_ConcurrentMajorSweeper>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_Sweeper_ptr_ref_Sweeper_ptr_ref_1091_f80ba(
        this: *mut Self,
        __args: *mut Sweeper,
    ) -> *mut Sweeper_ConcurrentMajorSweeper {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Sweeper_ConcurrentMajorSweeper>>::construct_271d(
                *__vector_layout_fe6c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fe6c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_fe6c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_Sweeper_ptr_ref_Sweeper_ptr_ref_1060_d9244(this, __args);
        }
        __vector_layout_fe6c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ConcurrentMinorSweeper {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_Sweeper_ptr_ref_Sweeper_ptr_ref_1060_4dc97(
        this: *mut Self,
        __args: *mut Sweeper,
    ) -> *mut Sweeper_ConcurrentMinorSweeper {
        rt::local!(v, __Cr___split_buffer_03b59<Sweeper_ConcurrentMinorSweeper>);
        __Cr___split_buffer_03b59::<Sweeper_ConcurrentMinorSweeper>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_83ee::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4648::end(v as *mut __split_buffer_size_layout_4648);
        allocator_traits::<allocator<Sweeper_ConcurrentMinorSweeper>>::construct_e6e9(
            *__vector_layout_83ee::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4648::__set_sentinel(v as *mut __split_buffer_size_layout_4648, end);
        __vector_layout_83ee::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Sweeper_ConcurrentMinorSweeper>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_Sweeper_ptr_ref_Sweeper_ptr_ref_1091_5976a(
        this: *mut Self,
        __args: *mut Sweeper,
    ) -> *mut Sweeper_ConcurrentMinorSweeper {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Sweeper_ConcurrentMinorSweeper>>::construct_e6e9(
                *__vector_layout_83ee::__alloc(&raw mut (*this).__layout_),
                __vector_layout_83ee::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_83ee::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_Sweeper_ptr_ref_Sweeper_ptr_ref_1060_4dc97(this, __args);
        }
        __vector_layout_83ee::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_MarkingItem {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_51ac(
        this: *mut Self,
        __args: *mut MutablePage,
        __args_2: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_3: *mut SlotSet,
        __args_4: *mut SlotSet,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        rt::local!(v, __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>);
        __Cr___split_buffer_03b59::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c755::end(v as *mut __split_buffer_size_layout_c755);
        allocator_traits::<allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>>::construct_MarkingItem_1444(*__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_), end, __args, __args_2, __args_3, __args_4);
        end = end.add(1);
        __split_buffer_size_layout_c755::__set_sentinel(v as *mut __split_buffer_size_layout_c755, end);
        __vector_layout_MarkingItem_bf17::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ba99(
        this: *mut Self,
        __args: *mut MutablePage,
        __args_2: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_3: *mut TypedSlotSet,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        rt::local!(v, __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>);
        __Cr___split_buffer_03b59::<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c755::end(v as *mut __split_buffer_size_layout_c755);
        allocator_traits::<allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>>::construct_MarkingItem_178d(*__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_), end, __args, __args_2, __args_3);
        end = end.add(1);
        __split_buffer_size_layout_c755::__set_sentinel(v as *mut __split_buffer_size_layout_c755, end);
        __vector_layout_MarkingItem_bf17::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_870a(
        this: *mut Self,
        __args: *mut MutablePage,
        __args_2: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_3: *mut SlotSet,
        __args_4: *mut SlotSet,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>>::construct_MarkingItem_1444(*__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_), __vector_layout_MarkingItem_bf17::__end_ptr(&raw mut (*this).__layout_), __args, __args_2, __args_3, __args_4);
            __vector_layout_MarkingItem_bf17::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_51ac(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout_MarkingItem_bf17::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_bc9c(
        this: *mut Self,
        __args: *mut MutablePage,
        __args_2: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_SlotsType,
        __args_3: *mut TypedSlotSet,
    ) -> *mut YoungGenerationRememberedSetsMarkingWorklist_MarkingItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>>::construct_MarkingItem_178d(*__vector_layout_MarkingItem_bf17::__alloc(&raw mut (*this).__layout_), __vector_layout_MarkingItem_bf17::__end_ptr(&raw mut (*this).__layout_), __args, __args_2, __args_3);
            __vector_layout_MarkingItem_bf17::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ba99(this, __args, __args_2, __args_3);
        }
        __vector_layout_MarkingItem_bf17::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BaselineCompilerTask {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_b2e0(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut PersistentHandles,
        __args_3: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) -> *mut BaselineCompilerTask {
        rt::local!(v, __Cr___split_buffer_03b59<BaselineCompilerTask>);
        __Cr___split_buffer_03b59::<BaselineCompilerTask>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_14b8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8547::end(v as *mut __split_buffer_size_layout_8547);
        allocator_traits::<allocator<BaselineCompilerTask>>::construct_d085(
            *__vector_layout_14b8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_8547::__set_sentinel(v as *mut __split_buffer_size_layout_8547, end);
        __vector_layout_14b8::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<BaselineCompilerTask>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_2377(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut PersistentHandles,
        __args_3: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) -> *mut BaselineCompilerTask {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BaselineCompilerTask>>::construct_d085(
                *__vector_layout_14b8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_14b8::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_14b8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_b2e0(this, __args, __args_2, __args_3);
        }
        __vector_layout_14b8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BigUnit {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_52cf(
        this: *mut Self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> *mut CompilationUnitQueues_BigUnit {
        rt::local!(v, __Cr___split_buffer_03b59<CompilationUnitQueues_BigUnit>);
        __Cr___split_buffer_03b59::<CompilationUnitQueues_BigUnit>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BigUnit_allocator_BigUnit::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ad6c::end(v as *mut __split_buffer_size_layout_ad6c);
        allocator_traits::<allocator<CompilationUnitQueues_BigUnit>>::construct_BigUnit_fcae(
            *__vector_layout_BigUnit_allocator_BigUnit::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_ad6c::__set_sentinel(v as *mut __split_buffer_size_layout_ad6c, end);
        __vector_layout_BigUnit_allocator_BigUnit::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<CompilationUnitQueues_BigUnit>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_bf31(
        this: *mut Self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> *mut CompilationUnitQueues_BigUnit {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CompilationUnitQueues_BigUnit>>::construct_BigUnit_fcae(
                *__vector_layout_BigUnit_allocator_BigUnit::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BigUnit_allocator_BigUnit::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_BigUnit_allocator_BigUnit::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_52cf(this, __args, __args_2);
        }
        __vector_layout_BigUnit_allocator_BigUnit::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_NonblockingPriorityUnit {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_7854(
        this: *mut Self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
        rt::local!(v, __Cr___split_buffer_03b59<CompilationUnitQueues_NonblockingPriorityUnit>);
        __Cr___split_buffer_03b59::<CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f121::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_89f2::end(v as *mut __split_buffer_size_layout_89f2);
        allocator_traits::<allocator<CompilationUnitQueues_NonblockingPriorityUnit>>::construct_abb9(
            *__vector_layout_f121::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_89f2::__set_sentinel(v as *mut __split_buffer_size_layout_89f2, end);
        __vector_layout_f121::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<CompilationUnitQueues_NonblockingPriorityUnit>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_d717(
        this: *mut Self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CompilationUnitQueues_NonblockingPriorityUnit>>::construct_abb9(
                *__vector_layout_f121::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f121::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_f121::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_7854(this, __args, __args_2);
        }
        __vector_layout_f121::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Line {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_const_i8_ptr_usize_ref_u32_ref(
        this: *mut Self,
        __args: *const i8,
        __args_2: usize,
        __args_3: u32,
    ) -> *mut MultiLineStringBuilder_Line {
        rt::local!(v, __Cr___split_buffer_03b59<MultiLineStringBuilder_Line>);
        __Cr___split_buffer_03b59::<MultiLineStringBuilder_Line>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Line_allocator_Line::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3f28::end(v as *mut __split_buffer_size_layout_3f28);
        allocator_traits::<allocator<MultiLineStringBuilder_Line>>::construct_Line_f53a(
            *__vector_layout_Line_allocator_Line::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_3f28::__set_sentinel(v as *mut __split_buffer_size_layout_3f28, end);
        __vector_layout_Line_allocator_Line::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<MultiLineStringBuilder_Line>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_const_i8_ptr_usize_ref_u32_ref(
        this: *mut Self,
        __args: *const i8,
        __args_2: usize,
        __args_3: u32,
    ) -> *mut MultiLineStringBuilder_Line {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MultiLineStringBuilder_Line>>::construct_Line_f53a(
                *__vector_layout_Line_allocator_Line::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Line_allocator_Line::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_Line_allocator_Line::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_const_i8_ptr_usize_ref_u32_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_Line_allocator_Line::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmDataSegment {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_bool_ref_0323(
        this: *mut Self,
        __args: bool,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: u32,
        __args_4: ConstantExpression,
        __args_5: WireBytesRef,
    ) -> *mut WasmDataSegment {
        rt::local!(v, __Cr___split_buffer_03b59<WasmDataSegment>);
        __Cr___split_buffer_03b59::<WasmDataSegment>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a902::end(v as *mut __split_buffer_size_layout_a902);
        allocator_traits::<allocator<WasmDataSegment>>::construct_WasmDataSegment_54bf(
            *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout_a902::__set_sentinel(v as *mut __split_buffer_size_layout_a902, end);
        __vector_layout_WasmDataSegment_3388::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmDataSegment>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_bool_ref_8d57(
        this: *mut Self,
        __args: bool,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: u32,
        __args_4: ConstantExpression,
        __args_5: WireBytesRef,
    ) -> *mut WasmDataSegment {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmDataSegment>>::construct_WasmDataSegment_54bf(
                *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmDataSegment_3388::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
            );
            __vector_layout_WasmDataSegment_3388::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_bool_ref_0323(this, __args, __args_2, __args_3, __args_4, __args_5);
        }
        __vector_layout_WasmDataSegment_3388::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmStringRefLiteral {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_WireBytesRef_ref(
        this: *mut Self,
        __args: WireBytesRef,
    ) -> *mut WasmStringRefLiteral {
        rt::local!(v, __Cr___split_buffer_03b59<WasmStringRefLiteral>);
        __Cr___split_buffer_03b59::<WasmStringRefLiteral>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5de4::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a075::end(v as *mut __split_buffer_size_layout_a075);
        allocator_traits::<allocator<WasmStringRefLiteral>>::construct_8220(
            *__vector_layout_5de4::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a075::__set_sentinel(v as *mut __split_buffer_size_layout_a075, end);
        __vector_layout_5de4::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmStringRefLiteral>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_WireBytesRef_ref(this: *mut Self, __args: WireBytesRef) -> *mut WasmStringRefLiteral {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmStringRefLiteral>>::construct_8220(
                *__vector_layout_5de4::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5de4::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5de4::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_WireBytesRef_ref(this, __args);
        }
        __vector_layout_5de4::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmTable {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_bb9b7(this: *mut Self) -> *mut WasmTable {
        rt::local!(v, __Cr___split_buffer_03b59<WasmTable>);
        __Cr___split_buffer_03b59::<WasmTable>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmTable_allocator_WasmTable::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ae24::end(v as *mut __split_buffer_size_layout_ae24);
        allocator_traits::<allocator<WasmTable>>::construct_WasmTable_0(
            *__vector_layout_WasmTable_allocator_WasmTable::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_ae24::__set_sentinel(v as *mut __split_buffer_size_layout_ae24, end);
        __vector_layout_WasmTable_allocator_WasmTable::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmTable>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_f2b5d(this: *mut Self) -> *mut WasmTable {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmTable>>::construct_WasmTable_0(
                *__vector_layout_WasmTable_allocator_WasmTable::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmTable_allocator_WasmTable::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_WasmTable_allocator_WasmTable::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_bb9b7(this);
        }
        __vector_layout_WasmTable_allocator_WasmTable::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_06e0 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_f49cb(
        this: *mut Self,
    ) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
        rt::local!(v, __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalMark>);
        __Cr___split_buffer_03b59::<GarbageCollectionFullMainThreadIncrementalMark>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0bdc::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8212::end(v as *mut __split_buffer_size_layout_8212);
        allocator_traits::<allocator<GarbageCollectionFullMainThreadIncrementalMark>>::construct_eb90(
            *__vector_layout_0bdc::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_8212::__set_sentinel(v as *mut __split_buffer_size_layout_8212, end);
        __vector_layout_0bdc::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalMark>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_88b51(this: *mut Self) -> *mut GarbageCollectionFullMainThreadIncrementalMark {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GarbageCollectionFullMainThreadIncrementalMark>>::construct_eb90(
                *__vector_layout_0bdc::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0bdc::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_0bdc::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_f49cb(this);
        }
        __vector_layout_0bdc::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_2f5f {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_88b7d(
        this: *mut Self,
    ) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
        rt::local!(v, __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalSweep>);
        __Cr___split_buffer_03b59::<GarbageCollectionFullMainThreadIncrementalSweep>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_1ce9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d526::end(v as *mut __split_buffer_size_layout_d526);
        allocator_traits::<allocator<GarbageCollectionFullMainThreadIncrementalSweep>>::construct_01fb(
            *__vector_layout_1ce9::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_d526::__set_sentinel(v as *mut __split_buffer_size_layout_d526, end);
        __vector_layout_1ce9::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalSweep>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_7d6bd(
        this: *mut Self,
    ) -> *mut GarbageCollectionFullMainThreadIncrementalSweep {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GarbageCollectionFullMainThreadIncrementalSweep>>::construct_01fb(
                *__vector_layout_1ce9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_1ce9::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_1ce9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_88b7d(this);
        }
        __vector_layout_1ce9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_Segment_cdbb0 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_0a21f(this: *mut Self) -> *mut ErrorSupport_Segment {
        rt::local!(v, __Cr___split_buffer_03b59<ErrorSupport_Segment>);
        __Cr___split_buffer_03b59::<ErrorSupport_Segment>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_Segment_allocator_Segment_8534a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_015d::end(v as *mut __split_buffer_size_layout_015d);
        allocator_traits::<allocator<ErrorSupport_Segment>>::construct_Segment_0(
            *__Cr___vector_layout_Segment_allocator_Segment_8534a::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_015d::__set_sentinel(v as *mut __split_buffer_size_layout_015d, end);
        __Cr___vector_layout_Segment_allocator_Segment_8534a::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<ErrorSupport_Segment>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_bc641(this: *mut Self) -> *mut ErrorSupport_Segment {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ErrorSupport_Segment>>::construct_Segment_0(
                *__Cr___vector_layout_Segment_allocator_Segment_8534a::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_Segment_allocator_Segment_8534a::__end_ptr(&raw mut (*this).__layout_),
            );
            __Cr___vector_layout_Segment_allocator_Segment_8534a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_0a21f(this);
        }
        __Cr___vector_layout_Segment_allocator_Segment_8534a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EnvelopeEncoder {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_d88fd(this: *mut Self) -> *mut EnvelopeEncoder {
        rt::local!(v, __Cr___split_buffer_03b59<EnvelopeEncoder>);
        __Cr___split_buffer_03b59::<EnvelopeEncoder>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EnvelopeEncoder_8400::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5241::end(v as *mut __split_buffer_size_layout_5241);
        allocator_traits::<allocator<EnvelopeEncoder>>::construct_EnvelopeEncoder_0(
            *__vector_layout_EnvelopeEncoder_8400::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_5241::__set_sentinel(v as *mut __split_buffer_size_layout_5241, end);
        __vector_layout_EnvelopeEncoder_8400::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<EnvelopeEncoder>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_c86c4(this: *mut Self) -> *mut EnvelopeEncoder {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnvelopeEncoder>>::construct_EnvelopeEncoder_0(
                *__vector_layout_EnvelopeEncoder_8400::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EnvelopeEncoder_8400::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_EnvelopeEncoder_8400::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_d88fd(this);
        }
        __vector_layout_EnvelopeEncoder_8400::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ContainerState {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DictionaryValue_ptr_ref(
        this: *mut Self,
        __args: *mut DictionaryValue,
    ) -> *mut ValueParserHandler_ContainerState {
        rt::local!(v, __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>);
        __Cr___split_buffer_03b59::<ValueParserHandler_ContainerState>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_991f::end(v as *mut __split_buffer_size_layout_991f);
        allocator_traits::<allocator<ValueParserHandler_ContainerState>>::construct_ContainerState_604d(
            *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_991f::__set_sentinel(v as *mut __split_buffer_size_layout_991f, end);
        __vector_layout_ContainerState_7c89::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ListValue_ptr_ref(
        this: *mut Self,
        __args: *mut ListValue,
    ) -> *mut ValueParserHandler_ContainerState {
        rt::local!(v, __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>);
        __Cr___split_buffer_03b59::<ValueParserHandler_ContainerState>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_991f::end(v as *mut __split_buffer_size_layout_991f);
        allocator_traits::<allocator<ValueParserHandler_ContainerState>>::construct_ContainerState_8529(
            *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_991f::__set_sentinel(v as *mut __split_buffer_size_layout_991f, end);
        __vector_layout_ContainerState_7c89::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DictionaryValue_ptr_ref(
        this: *mut Self,
        __args: *mut DictionaryValue,
    ) -> *mut ValueParserHandler_ContainerState {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ValueParserHandler_ContainerState>>::construct_ContainerState_604d(
                *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ContainerState_7c89::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ContainerState_7c89::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DictionaryValue_ptr_ref(this, __args);
        }
        __vector_layout_ContainerState_7c89::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ListValue_ptr_ref(
        this: *mut Self,
        __args: *mut ListValue,
    ) -> *mut ValueParserHandler_ContainerState {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ValueParserHandler_ContainerState>>::construct_ContainerState_8529(
                *__vector_layout_ContainerState_7c89::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ContainerState_7c89::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ContainerState_7c89::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ListValue_ptr_ref(this, __args);
        }
        __vector_layout_ContainerState_7c89::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SpillSlotInfo {
    #[inline]
    pub unsafe fn erase___wrap_iter_const_SpillSlotInfo_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const StraightForwardRegisterAllocator_SpillSlotInfo>,
    ) -> __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo> {
        rt::check!(!op_eq_194::<StraightForwardRegisterAllocator_SpillSlotInfo>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps =
            __Cr_op_sub_T_T_218_d2053::<StraightForwardRegisterAllocator_SpillSlotInfo>(__position, Self::cbegin(this));
        let p = __vector_layout_SpillSlotInfo_b428::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end(
            this,
            __Cr_move__T_T_T_118_e2d17::<StraightForwardRegisterAllocator_SpillSlotInfo, 9>(
                p.add(1),
                __vector_layout_SpillSlotInfo_b428::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __Cr_resize_usize_4583c(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_abf5d(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u32>);
                __Cr___split_buffer_03b59::<u32>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_BigO_allocator_BigO::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u32>::__Cr___construct_at_end_usize_6186f(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_BigO_allocator_BigO::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<u32>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_BigO_allocator_BigO::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_LocalUnchecked_Value {
    #[inline]
    pub unsafe fn __Cr_resize_usize_e799f(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_940d1(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<LocalUnchecked<Value>>);
                __Cr___split_buffer_03b59::<LocalUnchecked<Value>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_855b::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<LocalUnchecked<Value>>::__Cr___construct_at_end_usize_85a2b(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_855b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<LocalUnchecked<Value>>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_855b::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}
