//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::{__libcpp_verbose_abort_87ddb, icu_78_ctor_UnicodeString_ref_6bcf6, icu_78_dtor_7fb41};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_667c0, __policy_storage};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_8380b, __Cr___construct_at_T_T_T_43_4294d, __construct_at_u32_ptr, __construct_at_u8_ptr,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider, unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b,
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_copy_assign_base_function_fn_0_ea88f,
    __Cr___optional_copy_base_PendingSplice_0_f4889, __Cr___optional_copy_base_def05,
    __Cr___optional_copy_base_function_fn_0_3e189, __Cr___optional_copy_base_function_fn_0_50e22,
    __Cr___optional_destruct_base_48189, __Cr___optional_destruct_base_85709, __Cr___optional_move_assign_base_0df29,
    __Cr___optional_move_assign_base_PendingSplice_0_255c0, __Cr___optional_move_assign_base_a32dd,
    __Cr___optional_move_assign_base_function_fn_0_5090a, __Cr___optional_move_base_2a4f5,
    __Cr___optional_move_base_FunctionRef_fn_1_d0d90, __Cr___optional_move_base_FunctionRef_fn_1_ff5f8,
    __Cr___optional_move_base_PendingSplice_0_1318e, __Cr___optional_move_base_Type_1_0381d,
    __Cr___optional_move_base_Type_1_cb762, __Cr___optional_move_base_function_fn_0_1039c,
    __Cr___optional_move_base_function_fn_0_8ffec, __Cr___optional_storage_base_FunctionRef_fn_38946,
    __Cr___optional_storage_base_FunctionRef_fn_6a5e4, __Cr___optional_storage_base_PendingSplice_a3966,
    __Cr___optional_storage_base_Type_34614, __Cr___optional_storage_base_Type_ba89e,
    __Cr___optional_storage_base_Variable_cf16b, __Cr___optional_storage_base_function_fn_02044,
    __Cr___optional_storage_base_function_fn_aa79f, __Cr_optional_15d95, __Cr_optional_695cf,
    __Cr_optional_BlockState_32e4b, __Cr_optional_BlockState_871df, __Cr_optional_PendingSplice_15152,
    __Cr_optional_function_fn_e5b47, __optional_copy_assign_base_0902, __optional_copy_assign_base_18b4,
    __optional_copy_assign_base_31e3, __optional_copy_assign_base_368c, __optional_copy_assign_base_3c78,
    __optional_copy_assign_base_3f5a, __optional_copy_assign_base_3f60, __optional_copy_assign_base_5d77,
    __optional_copy_assign_base_6700, __optional_copy_assign_base_673a, __optional_copy_assign_base_6a71,
    __optional_copy_assign_base_7650, __optional_copy_assign_base_7bdd, __optional_copy_assign_base_7d9c,
    __optional_copy_assign_base_7f76, __optional_copy_assign_base_829c, __optional_copy_assign_base_8362,
    __optional_copy_assign_base_9f22, __optional_copy_assign_base_FastJsonStringifier_u16_0,
    __optional_copy_assign_base_InternalScope_0_0_0, __optional_copy_assign_base_Label_0,
    __optional_copy_assign_base_MutexGuard_0, __optional_copy_assign_base_RecursiveMutexGuard_0,
    __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0, __optional_copy_assign_base_WriteBarrierPromise_0,
    __optional_copy_assign_base_ZoneMap_i32_i32_0, __optional_copy_assign_base_c3c9, __optional_copy_assign_base_c9cd,
    __optional_copy_assign_base_d2be, __optional_copy_assign_base_da4a, __optional_copy_assign_base_ed80,
    __optional_copy_assign_base_ee70, __optional_copy_assign_base_f2e3, __optional_copy_assign_base_f4d9,
    __optional_copy_assign_base_fb7c, __optional_copy_assign_base_fd6b, __optional_copy_assign_base_ff29,
    __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0, __optional_copy_assign_base_string_0,
    __optional_copy_assign_base_weak_ptr_NativeModule_0, __optional_copy_base_0279, __optional_copy_base_09bc,
    __optional_copy_base_114e, __optional_copy_base_11af, __optional_copy_base_1fd9, __optional_copy_base_2ab9,
    __optional_copy_base_3805, __optional_copy_base_471e, __optional_copy_base_55e2, __optional_copy_base_5e9f,
    __optional_copy_base_6f17, __optional_copy_base_7bcc, __optional_copy_base_7ca4, __optional_copy_base_83a6,
    __optional_copy_base_8ac0, __optional_copy_base_9026, __optional_copy_base_9778,
    __optional_copy_base_AllocationCounter_0, __optional_copy_base_AllowReindexScope_0,
    __optional_copy_base_BasicBlockRef_0, __optional_copy_base_Binary_0, __optional_copy_base_BytecodeOffsetIterator_0,
    __optional_copy_base_CheckedAllocationSampler_0, __optional_copy_base_CodegenComponent_0,
    __optional_copy_base_CompactionSpace_0, __optional_copy_base_CompilationEnv_0,
    __optional_copy_base_CompileLazyTimingScope_0, __optional_copy_base_ContextScope_0,
    __optional_copy_base_CurrentScope_0, __optional_copy_base_DisableTemporaryObjectTracking_0,
    __optional_copy_base_DisallowJavascriptExecution_0, __optional_copy_base_ElementAccessInfo_0,
    __optional_copy_base_EmbedderStackStateScope_0, __optional_copy_base_ExceptionScope_0,
    __optional_copy_base_FastJsonStringifier_u16_0, __optional_copy_base_FlatContent_0,
    __optional_copy_base_GeneratorRecursionScope_0, __optional_copy_base_GlobalSafepointScope_0,
    __optional_copy_base_GraphComponent_0, __optional_copy_base_HeritageParsingScope_0,
    __optional_copy_base_HoleCheckElisionScope_0, __optional_copy_base_IgnoreLocalGCRequests_0,
    __optional_copy_base_InstructionComponent_0, __optional_copy_base_InternalScope_0_0_0,
    __optional_copy_base_IsolateSafepointScope_0, __optional_copy_base_JitPageReference_0,
    __optional_copy_base_Label_0, __optional_copy_base_LinearAreaOriginalData_0, __optional_copy_base_Local_0,
    __optional_copy_base_LoopInfo_0, __optional_copy_base_MaglevGraphLabellerScope_0,
    __optional_copy_base_MainAllocator_0, __optional_copy_base_MemoryAnalyzer_0,
    __optional_copy_base_MemoryChunkAllocationResult_0, __optional_copy_base_MicrotasksScope_0,
    __optional_copy_base_MutexGuard_0, __optional_copy_base_OFStream_0,
    __optional_copy_base_OptionalTimedHistogramScope_0, __optional_copy_base_OwnedRelativeTo_0,
    __optional_copy_base_ParkedMutexGuard_0, __optional_copy_base_PipelineData_0, __optional_copy_base_PipelineState_0,
    __optional_copy_base_PooledPage_0, __optional_copy_base_PooledVirtualMemory_0,
    __optional_copy_base_RecursiveMutexGuard_0, __optional_copy_base_RegisterComponent_0,
    __optional_copy_base_RwxMemoryWriteScope_0, __optional_copy_base_SafepointScope_0,
    __optional_copy_base_SetCurrentIsolateScope_0, __optional_copy_base_SideEffectCheckScope_0,
    __optional_copy_base_SmallVector_ValueNode_ptr_8_0, __optional_copy_base_StackStartScope_0,
    __optional_copy_base_StdoutStream_0, __optional_copy_base_String16_0, __optional_copy_base_SuppressDebug_0,
    __optional_copy_base_SweptPageState_0, __optional_copy_base_TFDataAndPipeline_0,
    __optional_copy_base_TimedHistogramScope_0, __optional_copy_base_TraceFunctionExit_0,
    __optional_copy_base_UnicodeString_0, __optional_copy_base_UnparkedScope_0, __optional_copy_base_VirtualMemory_0,
    __optional_copy_base_WriteBarrierPromise_0, __optional_copy_base_ZoneMap_i32_i32_0, __optional_copy_base_Zone_0,
    __optional_copy_base_a415, __optional_copy_base_a89c, __optional_copy_base_ade0, __optional_copy_base_b832,
    __optional_copy_base_c03c, __optional_copy_base_c079, __optional_copy_base_c910, __optional_copy_base_caf3,
    __optional_copy_base_ce1d, __optional_copy_base_dcf0, __optional_copy_base_dfde, __optional_copy_base_e4df,
    __optional_copy_base_e567, __optional_copy_base_e754, __optional_copy_base_ea46, __optional_copy_base_ecdd,
    __optional_copy_base_facc, __optional_copy_base_shared_ptr_WasmWrapperHandle_0, __optional_copy_base_string_0,
    __optional_copy_base_unique_ptr_Duration_0, __optional_copy_base_unique_ptr_Instant_0,
    __optional_copy_base_unique_ptr_ParsedDateTime_0, __optional_copy_base_unique_ptr_ParsedDate_0,
    __optional_copy_base_unique_ptr_ParsedZonedDateTime_0, __optional_copy_base_unique_ptr_PlainDateTime_0,
    __optional_copy_base_unique_ptr_PlainDate_0, __optional_copy_base_unique_ptr_PlainMonthDay_0,
    __optional_copy_base_unique_ptr_PlainTime_0, __optional_copy_base_unique_ptr_PlainYearMonth_0,
    __optional_copy_base_unique_ptr_Provider_0, __optional_copy_base_unique_ptr_ZonedDateTime_0,
    __optional_copy_base_weak_ptr_NativeModule_0, __optional_destruct_base_64d8,
    __optional_destruct_base_AllowHandleDereference_1, __optional_destruct_base_InternalScope_0_0_0,
    __optional_destruct_base_Label_0, __optional_destruct_base_SmallVector_ValueNode_ptr_8_0,
    __optional_destruct_base_Variable_1, __optional_destruct_base_ZoneMap_i32_i32_0,
    __optional_destruct_base_ZoneVector_ZoneVector_bool_0, __optional_destruct_base_f98b,
    __optional_destruct_base_function_fn_0, __optional_move_assign_base_0bb8, __optional_move_assign_base_0c33,
    __optional_move_assign_base_36e7, __optional_move_assign_base_385e, __optional_move_assign_base_41a5,
    __optional_move_assign_base_44bd, __optional_move_assign_base_4ad8, __optional_move_assign_base_58b8,
    __optional_move_assign_base_5a20, __optional_move_assign_base_5abe, __optional_move_assign_base_5b5e,
    __optional_move_assign_base_6594, __optional_move_assign_base_688e, __optional_move_assign_base_6f36,
    __optional_move_assign_base_71b1, __optional_move_assign_base_8185, __optional_move_assign_base_90cb,
    __optional_move_assign_base_97ad, __optional_move_assign_base_FastJsonStringifier_u16_0,
    __optional_move_assign_base_InternalScope_0_0_0, __optional_move_assign_base_Label_0,
    __optional_move_assign_base_MutexGuard_0, __optional_move_assign_base_RecursiveMutexGuard_0,
    __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0, __optional_move_assign_base_WriteBarrierPromise_0,
    __optional_move_assign_base_ZoneList_bool_0, __optional_move_assign_base_ZoneMap_i32_i32_0,
    __optional_move_assign_base_a11d, __optional_move_assign_base_a287, __optional_move_assign_base_ae87,
    __optional_move_assign_base_b595, __optional_move_assign_base_cff1, __optional_move_assign_base_cff2,
    __optional_move_assign_base_d0f6, __optional_move_assign_base_dffe, __optional_move_assign_base_e7c2,
    __optional_move_assign_base_f786, __optional_move_assign_base_fc4e,
    __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0, __optional_move_assign_base_string_0,
    __optional_move_assign_base_weak_ptr_NativeModule_0, __optional_move_base_029f, __optional_move_base_1201,
    __optional_move_base_149f, __optional_move_base_14d8, __optional_move_base_18f8, __optional_move_base_1efc,
    __optional_move_base_22f9, __optional_move_base_3427, __optional_move_base_38bf, __optional_move_base_4a47,
    __optional_move_base_4c2e, __optional_move_base_4e1f, __optional_move_base_5175, __optional_move_base_5fd5,
    __optional_move_base_6013, __optional_move_base_6103, __optional_move_base_651b, __optional_move_base_6cae,
    __optional_move_base_7688, __optional_move_base_84da, __optional_move_base_8d79, __optional_move_base_97a3,
    __optional_move_base_9bb3, __optional_move_base_AllocationCounter_0, __optional_move_base_AllowReindexScope_0,
    __optional_move_base_BasicBlockRef_0, __optional_move_base_Binary_0, __optional_move_base_BitVector_0,
    __optional_move_base_BytecodeOffsetIterator_0, __optional_move_base_CheckedAllocationSampler_0,
    __optional_move_base_CodegenComponent_0, __optional_move_base_CompactionSpace_0,
    __optional_move_base_CompilationEnv_0, __optional_move_base_CompileLazyTimingScope_0,
    __optional_move_base_ContextScope_0, __optional_move_base_CpuFeatureScope_0, __optional_move_base_CurrentScope_0,
    __optional_move_base_DirectHandle_Map_1, __optional_move_base_DisableTemporaryObjectTracking_0,
    __optional_move_base_DisallowGarbageCollection_1, __optional_move_base_DisallowJavascriptExecution_0,
    __optional_move_base_Disambiguation_1, __optional_move_base_DisplayCalendar_1,
    __optional_move_base_DisplayOffset_1, __optional_move_base_DisplayTimeZone_1,
    __optional_move_base_ElementAccessInfo_0, __optional_move_base_ElementOfImplCorpusType_1,
    __optional_move_base_EmbedderStackStateScope_0, __optional_move_base_ExceptionScope_0,
    __optional_move_base_FastJsonStringifier_u16_0, __optional_move_base_FeedbackNexus_1,
    __optional_move_base_FlatContent_0, __optional_move_base_GeneratorRecursionScope_0,
    __optional_move_base_GlobalSafepointScope_0, __optional_move_base_GraphComponent_0,
    __optional_move_base_HandlerTable_1, __optional_move_base_HeritageParsingScope_0,
    __optional_move_base_HoleCheckElisionScope_0, __optional_move_base_IgnoreLocalGCRequests_0,
    __optional_move_base_InstructionComponent_0, __optional_move_base_InternalScope_0_0_0,
    __optional_move_base_IsolateSafepointScope_0, __optional_move_base_JitPageReference_0,
    __optional_move_base_Label_0, __optional_move_base_LinearAreaOriginalData_0, __optional_move_base_Local_0,
    __optional_move_base_LoopInfo_0, __optional_move_base_LoopInvariantPropertyFilter_1,
    __optional_move_base_MaglevGraphLabellerScope_0, __optional_move_base_MainAllocator_0,
    __optional_move_base_MaybeDirectHandle_JSArray_1, __optional_move_base_MaybeDirectHandle_String__1,
    __optional_move_base_MemoryAnalyzer_0, __optional_move_base_MemoryChunkAllocationResult_0,
    __optional_move_base_MicrotasksScope_0, __optional_move_base_ModuleWireBytes_1, __optional_move_base_MutexGuard_0,
    __optional_move_base_NodeOriginTable_0, __optional_move_base_OFStream_0,
    __optional_move_base_OffsetDisambiguation_1, __optional_move_base_OptionalTimedHistogramScope_0,
    __optional_move_base_OwnedRelativeTo_0, __optional_move_base_ParkedMutexGuard_0,
    __optional_move_base_PipelineData_0, __optional_move_base_PipelineState_0, __optional_move_base_PooledPage_0,
    __optional_move_base_PooledVirtualMemory_0, __optional_move_base_ProfilingMigrationObserver_0,
    __optional_move_base_RecursiveMutexGuard_0, __optional_move_base_RegisterComponent_0,
    __optional_move_base_RwxMemoryWriteScope_0, __optional_move_base_SafepointScope_0,
    __optional_move_base_SetCurrentIsolateScope_0, __optional_move_base_SideEffectCheckScope_0,
    __optional_move_base_SmallVector_ValueNode_ptr_8_0, __optional_move_base_StackStartScope_0,
    __optional_move_base_StdoutStream_0, __optional_move_base_String16_0, __optional_move_base_SuppressDebug_0,
    __optional_move_base_SweptPageState_0, __optional_move_base_TFDataAndPipeline_0,
    __optional_move_base_TimedHistogramScope_0, __optional_move_base_TraceFunctionExit_0,
    __optional_move_base_UnicodeString_0, __optional_move_base_Unit_1, __optional_move_base_UnparkedScope_0,
    __optional_move_base_UseMap_0, __optional_move_base_ValueNode_ptr_1, __optional_move_base_ValueType_1,
    __optional_move_base_Value_1, __optional_move_base_VariableProxy_ptr_1, __optional_move_base_VirtualMemory_0,
    __optional_move_base_ZoneMap_i32_i32_0, __optional_move_base_Zone_0, __optional_move_base_a5e4,
    __optional_move_base_ac87, __optional_move_base_ae27, __optional_move_base_aeba, __optional_move_base_bool_1,
    __optional_move_base_cfdb, __optional_move_base_const_Operator_ptr_1, __optional_move_base_d24b,
    __optional_move_base_d46b, __optional_move_base_e5b8, __optional_move_base_f124, __optional_move_base_f210,
    __optional_move_base_f32_1, __optional_move_base_f360, __optional_move_base_f64_1, __optional_move_base_f744,
    __optional_move_base_fe24, __optional_move_base_isize_1, __optional_move_base_optional_usize_1,
    __optional_move_base_pair_Segment_CompactionResult_1, __optional_move_base_shared_ptr_WasmWrapperHandle_0,
    __optional_move_base_string_0, __optional_move_base_unique_ptr_Duration_0,
    __optional_move_base_unique_ptr_Instant_0, __optional_move_base_unique_ptr_ParsedDateTime_0,
    __optional_move_base_unique_ptr_ParsedDate_0, __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
    __optional_move_base_unique_ptr_PlainDateTime_0, __optional_move_base_unique_ptr_PlainDate_0,
    __optional_move_base_unique_ptr_PlainMonthDay_0, __optional_move_base_unique_ptr_PlainTime_0,
    __optional_move_base_unique_ptr_PlainYearMonth_0, __optional_move_base_unique_ptr_Provider_0,
    __optional_move_base_unique_ptr_ZonedDateTime_0, __optional_move_base_vector_f32_0,
    __optional_move_base_vector_f64_0, __optional_move_base_vector_pair_fn_void_ptr_0,
    __optional_move_base_vector_u32_0, __optional_move_base_vector_usize_0,
    __optional_move_base_weak_ptr_NativeModule_0, __optional_storage_base_04ff, __optional_storage_base_099c,
    __optional_storage_base_14db, __optional_storage_base_14f6, __optional_storage_base_1648,
    __optional_storage_base_180a, __optional_storage_base_199b, __optional_storage_base_19db,
    __optional_storage_base_1ff5, __optional_storage_base_20db, __optional_storage_base_2587,
    __optional_storage_base_258e, __optional_storage_base_287a, __optional_storage_base_291d,
    __optional_storage_base_342b, __optional_storage_base_34d3, __optional_storage_base_4047,
    __optional_storage_base_493c, __optional_storage_base_522f, __optional_storage_base_567f,
    __optional_storage_base_56c2, __optional_storage_base_5e5b, __optional_storage_base_8566,
    __optional_storage_base_98fc, __optional_storage_base_AllocationCounter,
    __optional_storage_base_AllowHandleDereference, __optional_storage_base_AllowReindexScope,
    __optional_storage_base_BasicBlockRef, __optional_storage_base_Binary, __optional_storage_base_BitVector,
    __optional_storage_base_BuiltinComponent, __optional_storage_base_BytecodeLivenessMap,
    __optional_storage_base_BytecodeOffsetIterator, __optional_storage_base_CheckedAllocationSampler,
    __optional_storage_base_CodegenComponent, __optional_storage_base_CollectionType,
    __optional_storage_base_CompactionSpace, __optional_storage_base_CompilationEnv,
    __optional_storage_base_CompileLazyTimingScope, __optional_storage_base_ContextScope,
    __optional_storage_base_CpuFeatureScope, __optional_storage_base_CurrentScope,
    __optional_storage_base_DirectHandle_Map, __optional_storage_base_DisableTemporaryObjectTracking,
    __optional_storage_base_DisallowGarbageCollection, __optional_storage_base_DisallowHeapAccess,
    __optional_storage_base_DisallowJavascriptExecution, __optional_storage_base_DisallowSandboxAccess,
    __optional_storage_base_Disambiguation, __optional_storage_base_DisplayCalendar,
    __optional_storage_base_DisplayOffset, __optional_storage_base_DisplayTimeZone,
    __optional_storage_base_ElementAccessInfo, __optional_storage_base_ElementOfImplCorpusType,
    __optional_storage_base_EmbedderStackStateScope, __optional_storage_base_ExceptionScope,
    __optional_storage_base_FastJsonStringifier_u16, __optional_storage_base_FeedbackNexus,
    __optional_storage_base_FeedbackSource, __optional_storage_base_FixedOpIndexSidetable_Liveness,
    __optional_storage_base_FlatContent, __optional_storage_base_FreezeCacheState, __optional_storage_base_GCCycle,
    __optional_storage_base_GeneratorRecursionScope, __optional_storage_base_GlobalSafepointScope,
    __optional_storage_base_GraphComponent, __optional_storage_base_HandlerTable,
    __optional_storage_base_HeritageParsingScope, __optional_storage_base_HoleCheckElisionScope,
    __optional_storage_base_IgnoreLocalGCRequests, __optional_storage_base_InstructionComponent,
    __optional_storage_base_InternalScope_0_0, __optional_storage_base_IsolateSafepointScope,
    __optional_storage_base_JitPageReference, __optional_storage_base_Label,
    __optional_storage_base_LinearAreaOriginalData, __optional_storage_base_Local, __optional_storage_base_LoopInfo,
    __optional_storage_base_LoopInvariantPropertyFilter, __optional_storage_base_MaglevGraphLabellerScope,
    __optional_storage_base_MainAllocator, __optional_storage_base_MapInference_MaglevGraphBuilder,
    __optional_storage_base_MaybeDirectHandle_JSArray, __optional_storage_base_MaybeDirectHandle_String_,
    __optional_storage_base_MemoryAnalyzer, __optional_storage_base_MemoryChunkAllocationResult,
    __optional_storage_base_MicrotasksScope, __optional_storage_base_ModuleWireBytes,
    __optional_storage_base_MutexGuard, __optional_storage_base_NodeOriginTable, __optional_storage_base_OFStream,
    __optional_storage_base_OffsetDisambiguation, __optional_storage_base_OpIndex,
    __optional_storage_base_OptionalTimedHistogramScope, __optional_storage_base_OwnedRelativeTo,
    __optional_storage_base_ParkedMutexGuard, __optional_storage_base_PartialDate,
    __optional_storage_base_PipelineData, __optional_storage_base_PipelineState, __optional_storage_base_PooledPage,
    __optional_storage_base_PooledVirtualMemory, __optional_storage_base_ProfilingMigrationObserver,
    __optional_storage_base_RandomNumberGenerator, __optional_storage_base_RecursiveMutexGuard,
    __optional_storage_base_RegisterComponent, __optional_storage_base_RwxMemoryWriteScope,
    __optional_storage_base_SafepointScope, __optional_storage_base_SetCurrentIsolateScope,
    __optional_storage_base_SideEffectCheckScope, __optional_storage_base_SmallVector_ValueNode_ptr_8,
    __optional_storage_base_StackStartScope, __optional_storage_base_StdoutStream, __optional_storage_base_String16,
    __optional_storage_base_SuppressDebug, __optional_storage_base_SweptPageState,
    __optional_storage_base_TFDataAndPipeline, __optional_storage_base_TimedHistogramScope,
    __optional_storage_base_TraceFunctionExit, __optional_storage_base_UnicodeString, __optional_storage_base_Unit,
    __optional_storage_base_UnparkedScope, __optional_storage_base_UseMap, __optional_storage_base_V_Word32,
    __optional_storage_base_Value, __optional_storage_base_ValueNode_ptr, __optional_storage_base_ValueType,
    __optional_storage_base_VariableProxy_ptr, __optional_storage_base_VirtualMemory,
    __optional_storage_base_WasmCompilationUnit, __optional_storage_base_WriteBarrierPromise,
    __optional_storage_base_Zone, __optional_storage_base_ZoneList_bool, __optional_storage_base_ZoneMap_i32_i32,
    __optional_storage_base_ZoneVector_ZoneVector_bool, __optional_storage_base_ZoneVector_pair_Variable_OpIndex,
    __optional_storage_base_ZoneVector_u8, __optional_storage_base_aa5e, __optional_storage_base_ae9d,
    __optional_storage_base_b01d, __optional_storage_base_b4dd, __optional_storage_base_b722,
    __optional_storage_base_b777, __optional_storage_base_bool, __optional_storage_base_c5ad,
    __optional_storage_base_c663, __optional_storage_base_const_CompilationDependency_ptr,
    __optional_storage_base_const_Operator_ptr, __optional_storage_base_da23, __optional_storage_base_e8b9,
    __optional_storage_base_ede1, __optional_storage_base_f32, __optional_storage_base_f64,
    __optional_storage_base_isize, __optional_storage_base_optional_Unit, __optional_storage_base_optional_Value,
    __optional_storage_base_optional_usize, __optional_storage_base_pair_Segment_CompactionResult,
    __optional_storage_base_shared_ptr_WasmWrapperHandle, __optional_storage_base_string,
    __optional_storage_base_string_view, __optional_storage_base_tuple,
    __optional_storage_base_tuple_V_Object_V_Word32_V_Word32, __optional_storage_base_unique_ptr_Duration,
    __optional_storage_base_unique_ptr_Instant, __optional_storage_base_unique_ptr_ParsedDate,
    __optional_storage_base_unique_ptr_ParsedDateTime, __optional_storage_base_unique_ptr_ParsedZonedDateTime,
    __optional_storage_base_unique_ptr_PlainDate, __optional_storage_base_unique_ptr_PlainDateTime,
    __optional_storage_base_unique_ptr_PlainMonthDay, __optional_storage_base_unique_ptr_PlainTime,
    __optional_storage_base_unique_ptr_PlainYearMonth, __optional_storage_base_unique_ptr_Provider,
    __optional_storage_base_unique_ptr_ZonedDateTime, __optional_storage_base_vector_pair_fn_void_ptr,
    __optional_storage_base_weak_ptr_NativeModule, optional_00e0, optional_0d0b, optional_183a, optional_19b0,
    optional_209d, optional_2183, optional_24a9, optional_252e, optional_2af2, optional_381f, optional_4202,
    optional_43c3, optional_4703, optional_54ef, optional_5b5c, optional_77dc, optional_7ba1, optional_7c18,
    optional_7f49, optional_88a9, optional_8909, optional_8ffe, optional_985c, optional_AllowHandleDereference,
    optional_FastJsonStringifier_u16, optional_FixedOpIndexSidetable_Liveness, optional_InternalScope_0_0,
    optional_Label, optional_MapInference_MaglevGraphBuilder, optional_MutexGuard, optional_RecursiveMutexGuard,
    optional_SmallVector_ValueNode_ptr_8, optional_VMState_1, optional_V_Word32, optional_Variable,
    optional_WriteBarrierPromise, optional_ZoneList_bool, optional_ZoneMap_i32_i32,
    optional_ZoneVector_ZoneVector_bool, optional_ZoneVector_u8, optional_b1c9, optional_bbc4, optional_c414,
    optional_cd02, optional_d4e0, optional_d5d3, optional_d7a1, optional_e447, optional_shared_ptr_WasmWrapperHandle,
    optional_string, optional_string_view, optional_weak_ptr_NativeModule,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__utility::pair::{pair, pair_Segment_CompactionResult};
use crate::lib::__vector::vector::{
    __Cr_vector_pair_fn_void_ptr_13e9a, vector_BigO, vector_ElementOfImplCorpusType, vector_f32, vector_f64,
};
use crate::lib::initializer_list::std__initializer_list_Variable_ptr_efc17;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::{Disambiguation_Value,
temporal_rs_Disambiguation};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::{DisplayCalendar_Value,
temporal_rs_DisplayCalendar};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::{DisplayOffset_Value,
temporal_rs_DisplayOffset};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::{DisplayTimeZone_Value,
temporal_rs_DisplayTimeZone};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::{OffsetDisambiguation_Value,
temporal_rs_OffsetDisambiguation};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_Value, temporal_rs_Unit,
};
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_V_Object_V_Word32_V_Word32, tuple_ValueNode_ptr_i32};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::IsNewGenerationTag;
use crate::src::ast::ast::VariableProxy;
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::scopes::{ClassScope, ClassScope_HeritageParsingScope, Scope};
use crate::src::base::functional::function_ref::{base_FunctionRef_fn_4e4b8, base_FunctionRef_fn_84929};
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::assembler::{AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::assert_scope::{
    DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler, internal_PerThreadAssertScopeEmpty_4cc17,
    internal_PerThreadAssertScopeEmpty_a2f5d, internal_PerThreadAssertScopeEmpty_b2a27,
};
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation_JitPageReference};
use crate::src::common::globals::{AllocationSpace, AllocationType, CompactionSpaceKind, Executability};
use crate::src::compiler::access_info::ElementAccessInfo;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessMap;
use crate::src::compiler::compilation_dependencies::{CompilationDependency, FieldConstnessDependency};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_call_reducer::JSCallReducerAssembler_ctor_Lambda;
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::{
    CodeAssemblerCompilationJob_TFDataAndPipeline, CodeAssemblerTurboshaftCompilationJob,
    PipelineCompilationJob_PipelineState,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_9a5c, Assembler_GraphVisitor, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00,
    Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2, Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c,
    Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86, Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128,
    Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6,
    Assembler_GraphVisitor_WasmRevecReducer, Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d,
    Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf,
    Assembler_GraphVisitor_c47c, Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor,
    Assembler_ee4f, CatchScopeImpl,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{MemoryAnalyzer, MemoryAnalyzer_AllocationFolding};
use crate::src::compiler::turboshaft::phase::{
    BuiltinComponent, CodegenComponent, GraphComponent, InstructionComponent, PipelineData, RegisterComponent,
    TurboshaftPipelineKind,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::turboshaft::types::{FloatType, Type};
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_00fa, __construct_at_057f, __construct_at_0e6b, __construct_at_0fdf, __construct_at_1027,
    __construct_at_10d9, __construct_at_1358, __construct_at_145b, __construct_at_1507, __construct_at_1764,
    __construct_at_1c79, __construct_at_2367, __construct_at_250f, __construct_at_251e, __construct_at_2e35,
    __construct_at_2e4c, __construct_at_2fad, __construct_at_354e, __construct_at_35b2, __construct_at_3d78,
    __construct_at_4acd, __construct_at_4dd2, __construct_at_4f43, __construct_at_5081, __construct_at_5603,
    __construct_at_5968, __construct_at_5bca, __construct_at_5d10, __construct_at_6011, __construct_at_657c,
    __construct_at_681d, __construct_at_6987, __construct_at_7b78, __construct_at_7f07, __construct_at_809d,
    __construct_at_827a, __construct_at_8491, __construct_at_9121, __construct_at_924c, __construct_at_9737,
    __construct_at_99b4, __construct_at_9b91, __construct_at_9ce4, __construct_at_9de6, __construct_at_9ed0,
    __construct_at_Binary_Binary_Binary_ptr, __construct_at_BitVector_i32_72a0, __construct_at_BuiltinComponent_7654,
    __construct_at_CodegenComponent_8785, __construct_at_CompactionSpace_0196, __construct_at_CompilationEnv_9f84,
    __construct_at_ContextScope_2649, __construct_at_CpuFeatureScope_4096, __construct_at_CurrentScope_13df,
    __construct_at_ExceptionScope_dc56, __construct_at_FeedbackNexus_265e, __construct_at_FreezeCacheState_d325,
    __construct_at_GraphComponent_60e5, __construct_at_GraphComponent_cf36, __construct_at_HandlerTable_2f6b,
    __construct_at_JitPageReference_e7c9, __construct_at_Label_3b8b, __construct_at_Local_a39b,
    __construct_at_MainAllocator_5f89, __construct_at_MainAllocator_b87b, __construct_at_MemoryAnalyzer_c496,
    __construct_at_MutexGuard_eeaf, __construct_at_NodeOriginTable_3b34, __construct_at_OFStream_d79c,
    __construct_at_OpIndex_V_Word32_OpIndex_ptr, __construct_at_ParkedMutexGuard_0167,
    __construct_at_PendingSplice_a433, __construct_at_PipelineData_e804, __construct_at_SafepointScope_0c45,
    __construct_at_StackStartScope_dbcc, __construct_at_StdoutStream_StdoutStream_ptr, __construct_at_String16_3572,
    __construct_at_String16_4795, __construct_at_String16_String16_String16_ptr, __construct_at_SuppressDebug_2444,
    __construct_at_UnparkedScope_c0e2, __construct_at_UseMap_Graph_ref_d1bf, __construct_at_Value_Unit_ref_Value_ptr,
    __construct_at_Variable_i32_Variable_ptr, __construct_at_VirtualMemory_ee11, __construct_at_ZoneList_bool_f9b6,
    __construct_at_ZoneMap_i32_i32_7aac, __construct_at_ZoneMap_i32_i32_8102, __construct_at_ZoneVector_u8_7904,
    __construct_at_Zone_b0d4, __construct_at_a734, __construct_at_a8bb, __construct_at_acf8, __construct_at_aea9,
    __construct_at_b065, __construct_at_b2f0, __construct_at_b981, __construct_at_ba6e, __construct_at_bc0d,
    __construct_at_bool_FlagValue_bool_ref_bool_ptr, __construct_at_bool_bool_ptr, __construct_at_c09c,
    __construct_at_c152, __construct_at_c257, __construct_at_c6ea, __construct_at_cf63, __construct_at_d084,
    __construct_at_d1a3, __construct_at_d5dd, __construct_at_dc86, __construct_at_dd38, __construct_at_dfe7,
    __construct_at_e18f, __construct_at_e22d, __construct_at_e4e6, __construct_at_e5ed, __construct_at_e812,
    __construct_at_ea8e, __construct_at_f64_i32_f64_ptr, __construct_at_f7a8, __construct_at_fa3e, __construct_at_fb34,
    __construct_at_fb5c, __construct_at_fc5d, __construct_at_function_fn_c299, __construct_at_function_fn_eb23,
    __construct_at_optional_Value_6d31, __construct_at_string_view_62ca, __construct_at_usize_i32_usize_ptr,
    __construct_at_usize_u32_usize_ptr,
};
use crate::src::debug::debug::{Debug, DisableTemporaryObjectTracking, SuppressDebug};
use crate::src::debug::debug_interface::SideEffectCheckScope;
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectHandle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationCounter;
use crate::src::heap::cppgc_internal::heap_base::{CheckedAllocationSampler, HeapBase};
use crate::src::heap::cppgc_internal::metric_recorder::MetricRecorder_GCCycle;
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_InternalScope, StatsCollector_ScopeId,
};
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{LinearAreaOriginalData, MainAllocator, MainAllocator_InGCTag};
use crate::src::heap::mark_compact::{MarkCompactCollector_ClearFlushedJsFunctions_Lambda, ProfilingMigrationObserver};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_allocator::MemoryAllocator_MemoryChunkAllocationResult;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpace, CompactionSpace_DestinationHeap, OldSpace};
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
use crate::src::heap::safepoint::{
    GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointScope, IsolateSafepointScope, SafepointScope,
};
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::Binary;
use crate::src::interpreter::bytecode_generator::{
    BytecodeGenerator, BytecodeGenerator_ContextScope, BytecodeGenerator_CurrentScope,
    BytecodeGenerator_HoleCheckElisionScope,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::json::json_stringifier::FastJsonStringifier;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{BasicBlockRef, Float64Constant, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursor, KnownNodeAspects, LoopInvariantPropertyFilter};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_LoopInfo;
use crate::src::maglev::maglev_map_inference::MapInference;
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_PendingSplice, SubgraphBase_3fd1_LabelForTrackingInterpreterFrameState, SubgraphBase_Label,
    SubgraphBase_Variable,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::dictionary::GlobalDictionary;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream_WriteBarrierPromise;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::Union_Smi_b316;
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_d881_CompactionResult;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler};
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffCompiler, LiftoffCompiler_TraceFunctionExit};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoder_NoValidationTag_LiftoffCompiler;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::fuzzing::random_module_generation::{BodyGen, BodyGen_GeneratorRecursionScope};
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSet, ZoneVector, ZoneVector_pair_Variable_OpIndex, internal_ZoneMap_10317};
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

impl __Cr___optional_destruct_base_85709<StackStartScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_2a5d0(this: *mut Self) {
        if (*this).__engaged_ {
            StackStartScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_44780(this: *mut Self) {
        if (*this).__engaged_ {
            StackStartScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SweepingState_SweptPageState> {
    #[inline]
    pub unsafe fn __Cr_dtor_fef58(this: *mut Self) {
        if (*this).__engaged_ {
            SweepingState_SweptPageState::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_SweptPageState(this: *mut Self, p1: in_place_t, __args: *mut SweepingState_SweptPageState) {
        SweepingState_SweptPageState::ctor_SweptPageState_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<CheckedAllocationSampler> {
    #[inline]
    pub unsafe fn __Cr_dtor_49bbd(this: *mut Self) {
        if (*this).__engaged_ {
            CheckedAllocationSampler::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_HeapBase_ref_50cc(
        p1: in_place_t,
        __args: *mut HeapBase,
        __args_3: *mut AllocationSampler,
    ) -> Self {
        Self { __val_: CheckedAllocationSampler::new(__args, __args_3), __engaged_: true }
    }
}

impl __optional_destruct_base_InternalScope_0_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cbcf8(this: *mut Self) {
        if (*this).__engaged_ {
            StatsCollector_InternalScope::<0, 0>::internal_dtor_17783(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_37bbb(this: *mut Self) {
        if (*this).__engaged_ {
            StatsCollector_InternalScope::<0, 0>::internal_dtor_17783(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<UnicodeString> {
    #[inline]
    pub unsafe fn __Cr_dtor_4ee86(this: *mut Self) {
        if (*this).__engaged_ {
            icu_78_dtor_7fb41(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_UnicodeString(this: *mut Self, p1: in_place_t, __args: *mut UnicodeString) {
        icu_78_ctor_UnicodeString_ref_6bcf6(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a8d1(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_function_fn_667c0::__Cr_dtor_a8e58(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_Lambda_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_8df93(&raw mut (*this).__val_, *__args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a19e8(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_dtor_ab987(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_in_place_t_Lambda_ref_96_6dcbf(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_ctor_Lambda_void_Lambda_647_be4a0(
            &raw mut (*this).__val_,
            *__args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_in_place_t_Lambda_ref_96_591c0(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_ctor_Lambda_void_Lambda_647_18f6d(
            &raw mut (*this).__val_,
            *__args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_in_place_t_Lambda_ref_96_a2a79(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_ctor_Lambda_void_Lambda_647_7df8d(
            &raw mut (*this).__val_,
            *__args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_in_place_t_Lambda_ref_96_0427f(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_ctor_Lambda_void_Lambda_647_868ad(
            &raw mut (*this).__val_,
            *__args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_in_place_t_Lambda_ref_96_0209a(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_ctor_Lambda_void_Lambda_647_eae83(
            &raw mut (*this).__val_,
            *__args,
        );
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_64d8 {
    #[inline]
    pub unsafe fn __Cr_dtor_6811c(this: *mut Self) {
        if (*this).__engaged_ {
            pair::<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>::__Cr_dtor_a8642(
                &raw mut (*this).__val_,
            );
        }
    }

    #[inline]
    pub unsafe fn new_343b(
        p1: in_place_t,
        __args: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self { __val_: pair::<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>::new_pair_JitPageReference_5d77_ref(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<shared_ptr<WasmWrapperHandle>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7d541(this: *mut Self) {
        if (*this).__engaged_ {
            <shared_ptr<WasmWrapperHandle>>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_WasmWrapperHandle_ref(p1: in_place_t, __args: shared_ptr<WasmWrapperHandle>) -> Self {
        Self { __val_: <shared_ptr<WasmWrapperHandle>>::__Cr_new_T_d58d3(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_Duration> {
    #[inline]
    pub unsafe fn __Cr_dtor_f077d(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_Duration::__Cr_dtor_d227d(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_Instant> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc214(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_Instant::__Cr_dtor_afd37(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_ParsedDate> {
    #[inline]
    pub unsafe fn __Cr_dtor_08e90(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_ParsedDate::__Cr_dtor_ab7f1(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_ParsedDateTime> {
    #[inline]
    pub unsafe fn __Cr_dtor_174fd(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_ParsedDateTime::__Cr_dtor_844be(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_ParsedZonedDateTime> {
    #[inline]
    pub unsafe fn __Cr_dtor_f64df(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_ParsedZonedDateTime::__Cr_dtor_70203(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_PlainDate> {
    #[inline]
    pub unsafe fn __Cr_dtor_25296(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_PlainDate::__Cr_dtor_ce774(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_PlainDateTime> {
    #[inline]
    pub unsafe fn __Cr_dtor_e6bca(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_PlainDateTime::__Cr_dtor_90109(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_PlainMonthDay> {
    #[inline]
    pub unsafe fn __Cr_dtor_3876c(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_PlainMonthDay::__Cr_dtor_fb504(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_PlainTime> {
    #[inline]
    pub unsafe fn __Cr_dtor_2ae5e(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_PlainTime::__Cr_dtor_298e4(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_PlainYearMonth> {
    #[inline]
    pub unsafe fn __Cr_dtor_35a9b(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_PlainYearMonth::__Cr_dtor_00c2f(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_Provider> {
    #[inline]
    pub unsafe fn __Cr_dtor_0da37(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_Provider::__Cr_dtor_48de0(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<unique_ptr_ZonedDateTime> {
    #[inline]
    pub unsafe fn __Cr_dtor_ce481(this: *mut Self) {
        if (*this).__engaged_ {
            unique_ptr_ZonedDateTime::__Cr_dtor_b449e(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<weak_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn __Cr_dtor_bf371(this: *mut Self) {
        if (*this).__engaged_ {
            weak_ptr::<NativeModule>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_NativeModule_ref(p1: in_place_t, __args: shared_ptr<NativeModule>) -> Self {
        Self { __val_: weak_ptr::<NativeModule>::new_T_1172(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<temporal_rs_OwnedRelativeTo> {
    #[inline]
    pub unsafe fn __Cr_dtor_14efa(this: *mut Self) {
        if (*this).__engaged_ {
            temporal_rs_OwnedRelativeTo::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_OwnedRelativeTo(p1: in_place_t, __args: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self { __val_: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<MicrotasksScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5a7a(this: *mut Self) {
        if (*this).__engaged_ {
            MicrotasksScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_d8b33(this: *mut Self) {
        if (*this).__engaged_ {
            MicrotasksScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<LockGuard<Mutex>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b8c0f(this: *mut Self) {
        if (*this).__engaged_ {
            LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_MutexGuard(p1: in_place_t, __args: *mut LockGuard<Mutex>) -> Self {
        Self { __val_: LockGuard::<Mutex>::new_MutexGuard_ref(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Mutex_ptr(p1: in_place_t, __args: *mut Mutex) -> Self {
        Self { __val_: LockGuard::<Mutex>::new(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_20083(this: *mut Self) {
        if (*this).__engaged_ {
            LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<LockGuard<RecursiveMutex>> {
    #[inline]
    pub unsafe fn __Cr_dtor_a38e0(this: *mut Self) {
        if (*this).__engaged_ {
            LockGuard::<RecursiveMutex>::base_dtor_3efab(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6ca93(this: *mut Self) {
        if (*this).__engaged_ {
            LockGuard::<RecursiveMutex>::base_dtor_3efab(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_SmallVector_ValueNode_ptr_8_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c3c24(this: *mut Self) {
        if (*this).__engaged_ {
            <base_SmallVector_fb147<*mut ValueNode, 8>>::base_dtor_3888b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_SmallVector_ValueNode_ptr_8(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        <base_SmallVector_fb147<*mut ValueNode, 8>>::base_ctor_T_7725f::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).__val_,
            __args,
        );
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<SideEffectCheckScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_186b4(this: *mut Self) {
        if (*this).__engaged_ {
            SideEffectCheckScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6eccb(this: *mut Self) {
        if (*this).__engaged_ {
            SideEffectCheckScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SweepingOnMutatorThreadForGlobalHandlesScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_ec207(this: *mut Self) {
        if (*this).__engaged_ {
            SweepingOnMutatorThreadForGlobalHandlesScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f323b(this: *mut Self) {
        if (*this).__engaged_ {
            SweepingOnMutatorThreadForGlobalHandlesScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<WeakProcessingForGlobalHandlesScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_c7021(this: *mut Self) {
        if (*this).__engaged_ {
            WeakProcessingForGlobalHandlesScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_20eda(this: *mut Self) {
        if (*this).__engaged_ {
            WeakProcessingForGlobalHandlesScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<AllocationCounter> {
    #[inline]
    pub unsafe fn __Cr_dtor_2bc80(this: *mut Self) {
        if (*this).__engaged_ {
            AllocationCounter::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e7819(this: *mut Self) {
        if (*this).__engaged_ {
            AllocationCounter::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<AllowReindexScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_37481(this: *mut Self) {
        if (*this).__engaged_ {
            AllowReindexScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_81d03(this: *mut Self) {
        if (*this).__engaged_ {
            AllowReindexScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ClassScope_HeritageParsingScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_22f02(this: *mut Self) {
        if (*this).__engaged_ {
            ClassScope_HeritageParsingScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0bd66(this: *mut Self) {
        if (*this).__engaged_ {
            ClassScope_HeritageParsingScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CompactionSpace> {
    #[inline]
    pub unsafe fn __Cr_dtor_4c50e(this: *mut Self) {
        if (*this).__engaged_ {
            CompactionSpace::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_641b4(this: *mut Self) {
        if (*this).__engaged_ {
            CompactionSpace::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<DisableTemporaryObjectTracking> {
    #[inline]
    pub unsafe fn __Cr_dtor_d213d(this: *mut Self) {
        if (*this).__engaged_ {
            DisableTemporaryObjectTracking::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_79bb1(this: *mut Self) {
        if (*this).__engaged_ {
            DisableTemporaryObjectTracking::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<DisallowJavascriptExecution> {
    #[inline]
    pub unsafe fn __Cr_dtor_748b5(this: *mut Self) {
        if (*this).__engaged_ {
            DisallowJavascriptExecution::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5c297(this: *mut Self) {
        if (*this).__engaged_ {
            DisallowJavascriptExecution::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<DisallowSideEffectsInInterruptHandler> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc3cc(this: *mut Self) {
        if (*this).__engaged_ {
            DisallowSideEffectsInInterruptHandler::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_9d5ee(this: *mut Self) {
        if (*this).__engaged_ {
            DisallowSideEffectsInInterruptHandler::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<EmbedderStackStateScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_fcfc3(this: *mut Self) {
        if (*this).__engaged_ {
            EmbedderStackStateScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_085d3(this: *mut Self) {
        if (*this).__engaged_ {
            EmbedderStackStateScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5e14(this: *mut Self) {
        if (*this).__engaged_ {
            FastJsonStringifier::<u16>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_98d5e(this: *mut Self) {
        if (*this).__engaged_ {
            FastJsonStringifier::<u16>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<GlobalSafepointScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_88d5d(this: *mut Self) {
        if (*this).__engaged_ {
            GlobalSafepointScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_35042(this: *mut Self) {
        if (*this).__engaged_ {
            GlobalSafepointScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<IgnoreLocalGCRequests> {
    #[inline]
    pub unsafe fn __Cr_dtor_8915d(this: *mut Self) {
        if (*this).__engaged_ {
            IgnoreLocalGCRequests::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_4ace3(this: *mut Self) {
        if (*this).__engaged_ {
            IgnoreLocalGCRequests::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<Isolate_ExceptionScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_b46b8(this: *mut Self) {
        if (*this).__engaged_ {
            Isolate_ExceptionScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_88dfb(this: *mut Self) {
        if (*this).__engaged_ {
            Isolate_ExceptionScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<IsolateSafepointScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_930c8(this: *mut Self) {
        if (*this).__engaged_ {
            IsolateSafepointScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_IsolateSafepointScope(this: *mut Self, p1: in_place_t, __args: *mut IsolateSafepointScope) {
        IsolateSafepointScope::ctor_IsolateSafepointScope_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_33546(this: *mut Self) {
        if (*this).__engaged_ {
            IsolateSafepointScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<LinearAreaOriginalData> {
    #[inline]
    pub unsafe fn __Cr_dtor_35216(this: *mut Self) {
        if (*this).__engaged_ {
            LinearAreaOriginalData::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_41e88(this: *mut Self) {
        if (*this).__engaged_ {
            LinearAreaOriginalData::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MainAllocator> {
    #[inline]
    pub unsafe fn __Cr_dtor_a4c18(this: *mut Self) {
        if (*this).__engaged_ {
            MainAllocator::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_76b0f(this: *mut Self) {
        if (*this).__engaged_ {
            MainAllocator::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MarkingWorklists_Local> {
    #[inline]
    pub unsafe fn __Cr_dtor_fae25(this: *mut Self) {
        if (*this).__engaged_ {
            MarkingWorklists_Local::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0878b(this: *mut Self) {
        if (*this).__engaged_ {
            MarkingWorklists_Local::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult> {
    #[inline]
    pub unsafe fn __Cr_dtor_27619(this: *mut Self) {
        if (*this).__engaged_ {
            MemoryAllocator_MemoryChunkAllocationResult::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_MemoryChunkAllocationResult(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        MemoryAllocator_MemoryChunkAllocationResult::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_d6226(this: *mut Self) {
        if (*this).__engaged_ {
            MemoryAllocator_MemoryChunkAllocationResult::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn __Cr_dtor_f9233(this: *mut Self) {
        if (*this).__engaged_ {
            MemoryPool_PooledVirtualMemory::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_PooledVirtualMemory(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut MemoryPool_PooledVirtualMemory,
    ) {
        MemoryPool_PooledVirtualMemory::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<OFStream> {
    #[inline]
    pub unsafe fn __Cr_dtor_0f528(this: *mut Self) {
        if (*this).__engaged_ {
            OFStream::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_4d625(this: *mut Self) {
        if (*this).__engaged_ {
            OFStream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<OptionalTimedHistogramScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_f6a79(this: *mut Self) {
        if (*this).__engaged_ {
            OptionalTimedHistogramScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_1dd4a(this: *mut Self) {
        if (*this).__engaged_ {
            OptionalTimedHistogramScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ParkedMutexGuard> {
    #[inline]
    pub unsafe fn __Cr_dtor_cc2b1(this: *mut Self) {
        if (*this).__engaged_ {
            ParkedMutexGuard::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_ac489(this: *mut Self) {
        if (*this).__engaged_ {
            ParkedMutexGuard::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<PooledPage> {
    #[inline]
    pub unsafe fn __Cr_dtor_4a965(this: *mut Self) {
        if (*this).__engaged_ {
            PooledPage::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_PooledPage(this: *mut Self, p1: in_place_t, __args: *mut PooledPage) {
        PooledPage::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_add5f(this: *mut Self) {
        if (*this).__engaged_ {
            RwxMemoryWriteScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_i8_array_ref(p1: in_place_t, __args: *const [i8; 22]) -> Self {
        Self { __val_: RwxMemoryWriteScope::new(__args as *const i8), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_aa3cb(this: *mut Self) {
        if (*this).__engaged_ {
            RwxMemoryWriteScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SafepointScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_62ffb(this: *mut Self) {
        if (*this).__engaged_ {
            SafepointScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e2bc4(this: *mut Self) {
        if (*this).__engaged_ {
            SafepointScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SetCurrentIsolateScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_a6607(this: *mut Self) {
        if (*this).__engaged_ {
            SetCurrentIsolateScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e11da(this: *mut Self) {
        if (*this).__engaged_ {
            SetCurrentIsolateScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SharedObjectConditionalSafePublishGuard> {
    #[inline]
    pub unsafe fn __Cr_dtor_21449(this: *mut Self) {
        if (*this).__engaged_ {
            SharedObjectConditionalSafePublishGuard::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_1788d(this: *mut Self) {
        if (*this).__engaged_ {
            SharedObjectConditionalSafePublishGuard::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<StdoutStream> {
    #[inline]
    pub unsafe fn __Cr_dtor_6347d(this: *mut Self) {
        if (*this).__engaged_ {
            StdoutStream::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_74352(this: *mut Self) {
        if (*this).__engaged_ {
            StdoutStream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SuppressDebug> {
    #[inline]
    pub unsafe fn __Cr_dtor_e2270(this: *mut Self) {
        if (*this).__engaged_ {
            SuppressDebug::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_17b95(this: *mut Self) {
        if (*this).__engaged_ {
            SuppressDebug::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ThreadIsolation_JitPageReference> {
    #[inline]
    pub unsafe fn __Cr_dtor_efea0(this: *mut Self) {
        if (*this).__engaged_ {
            ThreadIsolation_JitPageReference::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_JitPageReference(p1: in_place_t, __args: *mut ThreadIsolation_JitPageReference) -> Self {
        Self { __val_: ThreadIsolation_JitPageReference::new(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<TimedHistogramScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_94aca(this: *mut Self) {
        if (*this).__engaged_ {
            TimedHistogramScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6ca1e(this: *mut Self) {
        if (*this).__engaged_ {
            TimedHistogramScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<UnparkedScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_7e345(this: *mut Self) {
        if (*this).__engaged_ {
            UnparkedScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c120d(this: *mut Self) {
        if (*this).__engaged_ {
            UnparkedScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<VirtualMemory> {
    #[inline]
    pub unsafe fn __Cr_dtor_125f0(this: *mut Self) {
        if (*this).__engaged_ {
            VirtualMemory::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_VirtualMemory(this: *mut Self, p1: in_place_t, __args: *mut VirtualMemory) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<Zone> {
    #[inline]
    pub unsafe fn __Cr_dtor_01e0f(this: *mut Self) {
        if (*this).__engaged_ {
            Zone::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5c9d2(this: *mut Self) {
        if (*this).__engaged_ {
            Zone::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_ZoneMap_i32_i32_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_9434c(this: *mut Self) {
        if (*this).__engaged_ {
            internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_745b9(this: *mut Self) {
        if (*this).__engaged_ {
            internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BytecodeOffsetIterator> {
    #[inline]
    pub unsafe fn __Cr_dtor_ad62a(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeOffsetIterator::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6148f(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeOffsetIterator::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline> {
    #[inline]
    pub unsafe fn __Cr_dtor_d5538(this: *mut Self) {
        if (*this).__engaged_ {
            CodeAssemblerCompilationJob_TFDataAndPipeline::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_42766(this: *mut Self) {
        if (*this).__engaged_ {
            CodeAssemblerCompilationJob_TFDataAndPipeline::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState> {
    #[inline]
    pub unsafe fn __Cr_dtor_74e24(this: *mut Self) {
        if (*this).__engaged_ {
            PipelineCompilationJob_PipelineState::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_8d8a(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Isolate,
        __args_3: Handle<SharedFunctionInfo>,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut ZoneStats,
    ) {
        PipelineCompilationJob_PipelineState::ctor(&raw mut (*this).__val_, __args, __args_3, __args_4, __args_5);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_3d09a(this: *mut Self) {
        if (*this).__engaged_ {
            PipelineCompilationJob_PipelineState::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ee4f>> {
    #[inline]
    pub unsafe fn __Cr_dtor_05da1(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_ee4f>::turboshaft_dtor_6c658(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b4aa1(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_ee4f>::turboshaft_dtor_6c658(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_18f2>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e4fb8(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_18f2>::turboshaft_dtor_cac66(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b3bfb(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_18f2>::turboshaft_dtor_cac66(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a18e>> {
    #[inline]
    pub unsafe fn __Cr_dtor_61e3e(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_a18e>::turboshaft_dtor_0a6fe(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c2d51(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_a18e>::turboshaft_dtor_0a6fe(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_81c9>> {
    #[inline]
    pub unsafe fn __Cr_dtor_60be6(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_81c9>::turboshaft_dtor_8da4d(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_4681b(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_81c9>::turboshaft_dtor_8da4d(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_83cf>> {
    #[inline]
    pub unsafe fn __Cr_dtor_1bbfb(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_83cf>::turboshaft_dtor_f98cb(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_bb45d(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_83cf>::turboshaft_dtor_f98cb(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0103>> {
    #[inline]
    pub unsafe fn __Cr_dtor_bfc77(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_0103>::turboshaft_dtor_17188(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0fcf2(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_0103>::turboshaft_dtor_17188(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_ba3d>> {
    #[inline]
    pub unsafe fn __Cr_dtor_f69e0(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_ba3d>::turboshaft_dtor_0a76f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5098d(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_ba3d>::turboshaft_dtor_0a76f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_23d7>> {
    #[inline]
    pub unsafe fn __Cr_dtor_af8eb(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_23d7>::turboshaft_dtor_55fb7(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_1fd85(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_23d7>::turboshaft_dtor_55fb7(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_e513>> {
    #[inline]
    pub unsafe fn __Cr_dtor_70440(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_e513>::turboshaft_dtor_7b159(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e0794(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_e513>::turboshaft_dtor_7b159(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_8128>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7d3cd(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_8128>::turboshaft_dtor_b6519(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0f0fd(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_8128>::turboshaft_dtor_b6519(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9720>> {
    #[inline]
    pub unsafe fn __Cr_dtor_90988(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_9720>::turboshaft_dtor_895e1(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_8e360(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_9720>::turboshaft_dtor_895e1(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0a00>> {
    #[inline]
    pub unsafe fn __Cr_dtor_33238(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_0a00>::turboshaft_dtor_ebe33(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6143a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_0a00>::turboshaft_dtor_ebe33(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_5b86>> {
    #[inline]
    pub unsafe fn __Cr_dtor_3e0eb(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_5b86>::turboshaft_dtor_31eaa(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_dc85c(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_5b86>::turboshaft_dtor_31eaa(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9ab6>> {
    #[inline]
    pub unsafe fn __Cr_dtor_db09f(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_9ab6>::turboshaft_dtor_f9c7e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_ea5d8(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_9ab6>::turboshaft_dtor_f9c7e(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1865>> {
    #[inline]
    pub unsafe fn __Cr_dtor_fa794(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_1865>::turboshaft_dtor_06860(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_58a2f(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_1865>::turboshaft_dtor_06860(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7bc5>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7af64(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_7bc5>::turboshaft_dtor_8aa6c(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_3ce9e(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_7bc5>::turboshaft_dtor_8aa6c(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_46d9>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8f73b(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_46d9>::turboshaft_dtor_5795e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_64329(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_46d9>::turboshaft_dtor_5795e(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c1bf>> {
    #[inline]
    pub unsafe fn __Cr_dtor_f875b(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_c1bf>::turboshaft_dtor_83c68(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_7ae6a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_c1bf>::turboshaft_dtor_83c68(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_242c>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7a0a6(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_242c>::turboshaft_dtor_fd4b3(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_dcfc7(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_242c>::turboshaft_dtor_fd4b3(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a13d>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4f770(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_a13d>::turboshaft_dtor_cccd9(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_10664(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_a13d>::turboshaft_dtor_cccd9(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c47c>> {
    #[inline]
    pub unsafe fn __Cr_dtor_d3b8c(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_c47c>::turboshaft_dtor_9fd38(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_37403(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_c47c>::turboshaft_dtor_9fd38(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_bef9>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6e180(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_bef9>::turboshaft_dtor_76af4(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f8c5a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_bef9>::turboshaft_dtor_76af4(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>> {
    #[inline]
    pub unsafe fn __Cr_dtor_681d9(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_WasmRevecReducer>::turboshaft_dtor_303a1(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e91c8(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_WasmRevecReducer>::turboshaft_dtor_303a1(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b6124(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_WasmShuffleReducer>::turboshaft_dtor_f84ac(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_d1fee(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_WasmShuffleReducer>::turboshaft_dtor_f84ac(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor>> {
    #[inline]
    pub unsafe fn __Cr_dtor_33e4a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor>::turboshaft_dtor_7d234(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_9d7a9(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor>::turboshaft_dtor_7d234(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4ac39(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_ReschedulingReducer_GraphVisitor>::turboshaft_dtor_3c174(
                &raw mut (*this).__val_,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b307d(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_ReschedulingReducer_GraphVisitor>::turboshaft_dtor_3c174(
                &raw mut (*this).__val_,
            );
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_9a5c>> {
    #[inline]
    pub unsafe fn __Cr_dtor_92205(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_9a5c>::turboshaft_dtor_908d0(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5a504(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_9a5c>::turboshaft_dtor_908d0(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MemoryAnalyzer> {
    #[inline]
    pub unsafe fn __Cr_dtor_d228e(this: *mut Self) {
        if (*this).__engaged_ {
            MemoryAnalyzer::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_28c91(this: *mut Self) {
        if (*this).__engaged_ {
            MemoryAnalyzer::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<PipelineData> {
    #[inline]
    pub unsafe fn __Cr_dtor_142be(this: *mut Self) {
        if (*this).__engaged_ {
            PipelineData::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_d5c5d(this: *mut Self) {
        if (*this).__engaged_ {
            PipelineData::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CodegenComponent> {
    #[inline]
    pub unsafe fn __Cr_dtor_b150a(this: *mut Self) {
        if (*this).__engaged_ {
            CodegenComponent::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6dba0(this: *mut Self) {
        if (*this).__engaged_ {
            CodegenComponent::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<GraphComponent> {
    #[inline]
    pub unsafe fn __Cr_dtor_1ef05(this: *mut Self) {
        if (*this).__engaged_ {
            GraphComponent::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_cd80f(this: *mut Self) {
        if (*this).__engaged_ {
            GraphComponent::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<InstructionComponent> {
    #[inline]
    pub unsafe fn __Cr_dtor_93cfc(this: *mut Self) {
        if (*this).__engaged_ {
            InstructionComponent::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f4c28(this: *mut Self) {
        if (*this).__engaged_ {
            InstructionComponent::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<RegisterComponent> {
    #[inline]
    pub unsafe fn __Cr_dtor_fb0a0(this: *mut Self) {
        if (*this).__engaged_ {
            RegisterComponent::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_84e62(this: *mut Self) {
        if (*this).__engaged_ {
            RegisterComponent::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BytecodeGenerator_ContextScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_c12ac(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_ContextScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_da399(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_ContextScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BytecodeGenerator_CurrentScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_01035(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_CurrentScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_9123c(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_CurrentScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BytecodeGenerator_HoleCheckElisionScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_d228d(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_HoleCheckElisionScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5a36f(this: *mut Self) {
        if (*this).__engaged_ {
            BytecodeGenerator_HoleCheckElisionScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MaglevGraphLabellerScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_b2832(this: *mut Self) {
        if (*this).__engaged_ {
            MaglevGraphLabellerScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_eaa61(this: *mut Self) {
        if (*this).__engaged_ {
            MaglevGraphLabellerScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo> {
    #[inline]
    pub unsafe fn __Cr_dtor_eac95(this: *mut Self) {
        if (*this).__engaged_ {
            MaglevLoopPeeler_LoopInfo::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_LoopInfo(this: *mut Self, p1: in_place_t, __args: *mut MaglevLoopPeeler_LoopInfo) {
        MaglevLoopPeeler_LoopInfo::ctor_LoopInfo_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_Label_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7f4c2(this: *mut Self) {
        if (*this).__engaged_ {
            SubgraphBase_Label::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::dtor(
                &raw mut (*this).__val_,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c21af(this: *mut Self) {
        if (*this).__engaged_ {
            SubgraphBase_Label::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::dtor(
                &raw mut (*this).__val_,
            );
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CompileLazyTimingScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_1f1a8(this: *mut Self) {
        if (*this).__engaged_ {
            CompileLazyTimingScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f6081(this: *mut Self) {
        if (*this).__engaged_ {
            CompileLazyTimingScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit> {
    #[inline]
    pub unsafe fn __Cr_dtor_248d1(this: *mut Self) {
        if (*this).__engaged_ {
            LiftoffCompiler_TraceFunctionExit::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_81237(this: *mut Self) {
        if (*this).__engaged_ {
            LiftoffCompiler_TraceFunctionExit::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CompilationEnv> {
    #[inline]
    pub unsafe fn __Cr_dtor_9fc7c(this: *mut Self) {
        if (*this).__engaged_ {
            CompilationEnv::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_65bb6(this: *mut Self) {
        if (*this).__engaged_ {
            CompilationEnv::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BodyGen_GeneratorRecursionScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_09e2a(this: *mut Self) {
        if (*this).__engaged_ {
            BodyGen_GeneratorRecursionScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b25fe(this: *mut Self) {
        if (*this).__engaged_ {
            BodyGen_GeneratorRecursionScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<String16> {
    #[inline]
    pub unsafe fn __Cr_dtor_a8046(this: *mut Self) {
        if (*this).__engaged_ {
            String16::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_in_place_t_String16_ref_96_40521(
        this: *mut Self,
        p1: in_place_t,
        __args: *const String16,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_in_place_t_String16_ref_96_5ac06(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut String16,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_String16(this: *mut Self, p1: in_place_t, __args: *mut String16) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<Binary> {
    #[inline]
    pub unsafe fn __Cr_dtor_486b7(this: *mut Self) {
        if (*this).__engaged_ {
            Binary::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<String__FlatContent> {
    #[inline]
    pub unsafe fn new_FlatContent(p1: in_place_t, __args: *mut String__FlatContent) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<ElementAccessInfo> {
    #[inline]
    pub unsafe fn ctor_ElementAccessInfo(this: *mut Self, p1: in_place_t, __args: *mut ElementAccessInfo) {
        ElementAccessInfo::compiler_ctor_ElementAccessInfo_ref_e5dbb(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_48189<bool> {
    #[inline]
    pub unsafe fn __Cr_new_ca7ca() -> Self { Self { __val_: false, __engaged_: false } }

    #[inline]
    pub unsafe fn new_bool_ptr_ref(p1: in_place_t, __args: *const bool) -> Self {
        Self { __val_: !__args.is_null(), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_in_place_t_i32_ref_132_62f6b(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args != 0, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<f64> {
    #[inline]
    pub unsafe fn __Cr_new_50f17() -> Self { Self { __val_: 0.0, __engaged_: false } }

    #[inline]
    pub unsafe fn __Cr_new_i32_in_place_t_i32_ref_132_732ce(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args as f64, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<f32> {
    #[inline]
    pub unsafe fn __Cr_new_ee26f() -> Self { Self { __val_: 0.0, __engaged_: false } }
}

impl __Cr___optional_destruct_base_48189<isize> {
    #[inline]
    pub unsafe fn __Cr_new_320e0() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __Cr___optional_destruct_base_48189<*const CompilationDependency> {
    #[inline]
    pub unsafe fn new_FieldConstnessDependency_ptr(p1: in_place_t, __args: *mut FieldConstnessDependency) -> Self {
        Self { __val_: __args as *const CompilationDependency, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<*const Operator> {
    #[inline]
    pub unsafe fn new_4c00(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_b9db(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_4eaa(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_3eaa(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_dfcf(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_bbd8(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_d781(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_5b06(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_55bb(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_0e85(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_f881(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_6bb4(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_c837(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_6b06(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_f575(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_4661(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_e8a9(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_ed0d(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_6c24(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_2825(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_115d(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_4525(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_2e9e(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_8388(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_f828(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_ac07(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_582c(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_7620(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_e8ea(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_ea27(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_3030(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_03cc(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_72c3(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_7cb6(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_6e21(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_1ca5(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_8e41(
        p1: in_place_t,
        __args: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { __val_: &raw const (*__args).base.base.base, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<i32> {
    #[inline]
    pub unsafe fn __Cr_new_u32_in_place_t_u32_ref_132_20e91(p1: in_place_t, __args: u32) -> Self {
        Self { __val_: __args as i32, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, __args: usize) -> Self {
        Self { __val_: __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_ba376(p1: in_place_t, __args: Disambiguation_Value) -> Self {
        Self { __val_: temporal_rs_Disambiguation::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_a6709(p1: in_place_t, __args: DisplayCalendar_Value) -> Self {
        Self { __val_: temporal_rs_DisplayCalendar::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_c0821(p1: in_place_t, __args: DisplayOffset_Value) -> Self {
        Self { __val_: temporal_rs_DisplayOffset::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_e634c(p1: in_place_t, __args: DisplayTimeZone_Value) -> Self {
        Self { __val_: temporal_rs_DisplayTimeZone::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_c82d7(
        p1: in_place_t,
        __args: OffsetDisambiguation_Value,
    ) -> Self {
        Self { __val_: temporal_rs_OffsetDisambiguation::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<temporal_rs_Unit> {
    #[inline]
    pub unsafe fn __Cr_new_Value_in_place_t_Value_ref_132_cef3e(p1: in_place_t, __args: Unit_Value) -> Self {
        Self { __val_: temporal_rs_Unit::new(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<u32> {
    #[inline]
    pub unsafe fn __Cr_new_i32_in_place_t_i32_ref_132_7ce69(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args as u32, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_in_place_t_usize_ref_132_5b97b(p1: in_place_t, __args: usize) -> Self {
        Self { __val_: __args as u32, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<usize> {
    #[inline]
    pub unsafe fn new_f64(p1: in_place_t, __args: f64) -> Self {
        Self { __val_: rt::f64_to_usize(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_isize(p1: in_place_t, __args: isize) -> Self {
        Self { __val_: __args as usize, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_in_place_t_u32_ref_132_9c8c4(p1: in_place_t, __args: u32) -> Self {
        Self { __val_: __args as usize, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<base_FunctionRef_fn_4e4b8> {
    #[inline]
    pub unsafe fn __Cr_new_Lambda_ref_in_place_t_Lambda_ref_132_f5ff2(
        p1: in_place_t,
        __args: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self { __val_: base_FunctionRef_fn_4e4b8::base_new_Lambda_Lambda_ref_102_b8648(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<base_FunctionRef_fn_84929> {
    #[inline]
    pub unsafe fn __Cr_new_Lambda_ref_in_place_t_Lambda_ref_132_381f6(
        p1: in_place_t,
        __args: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self { __val_: base_FunctionRef_fn_84929::base_new_Lambda_Lambda_ref_102_50b7d(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_Handle_Map_ref(p1: in_place_t, __args: Handle<Map>) -> Self {
        Self { __val_: DirectHandle::<Map>::internal_new_T_674_f08ef(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<MaybeDirectHandle<JSArray>> {
    #[inline]
    pub unsafe fn new_DirectHandle_JSArray(p1: in_place_t, __args: DirectHandle<JSArray>) -> Self {
        Self { __val_: MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Handle_JSArray(p1: in_place_t, __args: Handle<JSArray>) -> Self {
        Self { __val_: MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<MaybeDirectHandle<String_>> {
    #[inline]
    pub unsafe fn new_MaybeHandle_String_(p1: in_place_t, __args: MaybeHandle<String_>) -> Self {
        Self { __val_: MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<internal_PerThreadAssertScopeEmpty_a2f5d<false>> {
    #[inline]
    pub unsafe fn new_in_place_t_132(p1: in_place_t) -> Self {
        Self { __val_: internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(), __engaged_: true }
    }
}

impl __optional_destruct_base_f98b {
    #[inline]
    pub unsafe fn new_Tagged_GlobalDictionary(p1: in_place_t, __args: internal_Tagged_c3d49<GlobalDictionary>) -> Self {
        Self {
            __val_: internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<GlobalDictionary>(
                __args,
            ),
            __engaged_: true,
        }
    }
}

impl __Cr___optional_destruct_base_48189<*mut VariableProxy> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: in_place_t, __args: *mut *mut rt::c_void) -> Self {
        Self { __val_: std::ptr::null_mut::<VariableProxy>(), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<Type> {
    #[inline]
    pub unsafe fn new_Float64Type(p1: in_place_t, __args: *mut FloatType<64>) -> Self {
        Self { __val_: (*__args).base, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<BasicBlockRef> {
    #[inline]
    pub unsafe fn ctor_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, __args: *mut BasicBlockRef) {
        BasicBlockRef::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_48189<*mut ValueNode> {
    #[inline]
    pub unsafe fn new_Float64Constant_ptr(p1: in_place_t, __args: *mut Float64Constant) -> Self {
        Self { __val_: &raw mut (*__args).base.base.base.base, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<ModuleWireBytes> {
    #[inline]
    pub unsafe fn new_span_const_u8(p1: in_place_t, __args: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self { __val_: ModuleWireBytes::new(base_Vector_d161b::<u8>::base_new_T_59_857cb(__args)), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<ValueType> {
    #[inline]
    pub unsafe fn new_IndependentHeapType_ref(p1: in_place_t, __args: IndependentHeapType) -> Self {
        Self { __val_: __args.base.to_ValueType(), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_IndependentValueType_ref(p1: in_place_t, __args: IndependentValueType) -> Self {
        Self { __val_: __args.to_ValueType(), __engaged_: true }
    }
}

impl __optional_storage_base_bool {
    #[inline]
    pub unsafe fn new_in_place_t_bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<bool>::new_bool_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_aeb70(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<bool>::__Cr_new_i32_in_place_t_i32_ref_132_62f6b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_995cd() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<bool>::__Cr_new_ca7ca(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_9b34f(this: *mut Self) {
        __construct_at_bool_bool_ptr(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_FlagValue_bool_ref(this: *mut Self, __args: FlagValue<bool>) {
        __construct_at_bool_FlagValue_bool_ref_bool_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn new_in_place_t_FieldConstnessDependency_ptr_ref(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const CompilationDependency>::new_FieldConstnessDependency_ptr(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_const_Operator_ptr {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_2159e(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_4c00(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedNoWri(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_d781(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_4eaa(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_7cb6(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_582c(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_964de(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_b9db(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_c837(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedSi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_dfcf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_55bb(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkWord32No(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_bbd8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedPoint(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_5b06(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_4525(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_ac07(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_2e9e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_03cc(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_8388(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_e8ea(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_6e21(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_ea27(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_6b06(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_8e41(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_72c3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_0e85(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_2825(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_1ca5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_f881(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_ed0d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_f575(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_6bb4(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_e8a9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_3eaa(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_6c24(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_3030(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_115d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_7620(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_4661(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const Operator>::new_f828(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_StackStartScope {
    #[inline]
    pub unsafe fn __Cr_dtor_f3a81(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<StackStartScope>::__Cr_dtor_2a5d0(
            this as *mut __Cr___optional_destruct_base_85709<StackStartScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_StackSlot_ref(this: *mut Self, __args: Stack_StackSlot) {
        __construct_at_StackStartScope_dbcc(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SweptPageState {
    #[inline]
    pub unsafe fn ctor_in_place_t_SweptPageState_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut SweepingState_SweptPageState,
    ) {
        __Cr___optional_destruct_base_85709::<SweepingState_SweptPageState>::ctor_SweptPageState(
            this as *mut __Cr___optional_destruct_base_85709<SweepingState_SweptPageState>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2e36(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SweepingState_SweptPageState>::__Cr_dtor_fef58(
            this as *mut __Cr___optional_destruct_base_85709<SweepingState_SweptPageState>,
        );
    }
}

impl __optional_storage_base_CheckedAllocationSampler {
    #[inline]
    pub unsafe fn new_in_place_t_HeapBase_ref_AllocationSampler_ref(
        p1: in_place_t,
        p2: *mut HeapBase,
        p3: *mut AllocationSampler,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<CheckedAllocationSampler>::new_HeapBase_ref_50cc(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b5c99(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CheckedAllocationSampler>::__Cr_dtor_49bbd(
            this as *mut __Cr___optional_destruct_base_85709<CheckedAllocationSampler>,
        );
    }
}

impl __optional_storage_base_InternalScope_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a25a2(this: *mut Self) {
        __optional_destruct_base_InternalScope_0_0_0::__Cr_dtor_cbcf8(
            this as *mut __optional_destruct_base_InternalScope_0_0_0,
        );
    }

    #[inline]
    pub unsafe fn __construct_StatsCollector_ptr_ref_ScopeId(
        this: *mut Self,
        __args: *mut StatsCollector,
        __args_2: StatsCollector_ScopeId,
    ) {
        __construct_at_4f43(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_f64 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_0cc76(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<f64>::__Cr_new_i32_in_place_t_i32_ref_132_732ce(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_a4b26() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<f64>::__Cr_new_50f17(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr___construct_i32_i32_ref_163_b2af1(this: *mut Self, __args: i32) {
        __construct_at_f64_i32_f64_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_f32 {
    #[inline]
    pub unsafe fn __Cr_new_0fcb0() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<f32>::__Cr_new_ee26f(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_UnicodeString {
    #[inline]
    pub unsafe fn ctor_in_place_t_UnicodeString_ref(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __Cr___optional_destruct_base_85709::<UnicodeString>::ctor_UnicodeString(
            this as *mut __Cr___optional_destruct_base_85709<UnicodeString>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_27f20(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<UnicodeString>::__Cr_dtor_4ee86(
            this as *mut __Cr___optional_destruct_base_85709<UnicodeString>,
        );
    }
}

impl __Cr___optional_storage_base_Type_ba89e {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_b0a24(p1: in_place_t, p2: u32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<i32>::__Cr_new_u32_in_place_t_u32_ref_132_20e91(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_UCollationResult(this: *mut Self, __opt: *mut __Cr_optional_15d95<i32>) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__Cr___construct_T_163_bb325(
                this,
                *__Cr___optional_storage_base_Type_ba89e::__Cr___get_cdaef(
                    __opt as *mut __Cr___optional_storage_base_Type_ba89e,
                ),
            );
        }
    }
}

impl __optional_storage_base_isize {
    #[inline]
    pub unsafe fn __Cr_new_58ce2() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<isize>::__Cr_new_320e0(), _of: std::marker::PhantomData }
    }
}

impl __Cr___optional_storage_base_function_fn_02044 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_f067a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_function_fn_667c0>::ctor_Lambda_ref(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3280a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_fn_667c0>::__Cr_dtor_9a8d1(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_8e2f9(
        this: *mut Self,
        __args: *const __Cr_function_fn_667c0,
    ) {
        __construct_at_function_fn_c299(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_8f9b(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_50e22) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_8e2f9(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_aa79f {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_3543e(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __optional_destruct_base_function_fn_0::__Cr_ctor_Lambda_in_place_t_Lambda_ref_96_591c0(
            this as *mut __optional_destruct_base_function_fn_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_c806c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __optional_destruct_base_function_fn_0::__Cr_ctor_Lambda_in_place_t_Lambda_ref_96_a2a79(
            this as *mut __optional_destruct_base_function_fn_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_15e08(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __optional_destruct_base_function_fn_0::__Cr_ctor_Lambda_in_place_t_Lambda_ref_96_0427f(
            this as *mut __optional_destruct_base_function_fn_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_738c1(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __optional_destruct_base_function_fn_0::__Cr_ctor_Lambda_in_place_t_Lambda_ref_96_6dcbf(
            this as *mut __optional_destruct_base_function_fn_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_894ed(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __optional_destruct_base_function_fn_0::__Cr_ctor_Lambda_in_place_t_Lambda_ref_96_0209a(
            this as *mut __optional_destruct_base_function_fn_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_df036(this: *mut Self) {
        __optional_destruct_base_function_fn_0::__Cr_dtor_a19e8(this as *mut __optional_destruct_base_function_fn_0);
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_f4356(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*const __policy_storage, *mut Node>,
    ) {
        __construct_at_function_fn_eb23(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_ad00(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_3e189) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_f4356(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }
}

impl __optional_storage_base_optional_usize {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_2c5d0(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<__Cr_optional_15d95<usize>>::new_usize_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_567f {
    #[inline]
    pub unsafe fn new_in_place_t_pair_JitPageReference_5d77_ref(
        p1: in_place_t,
        p2: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self { base: __optional_destruct_base_64d8::new_343b(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5cbb1(this: *mut Self) {
        __optional_destruct_base_64d8::__Cr_dtor_6811c(this as *mut __optional_destruct_base_64d8);
    }
}

impl __optional_storage_base_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
        p1: in_place_t,
        p2: shared_ptr<WasmWrapperHandle>,
    ) -> Self {
        Self { base: __Cr___optional_destruct_base_85709::<shared_ptr<WasmWrapperHandle>>::new_shared_ptr_WasmWrapperHandle_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2ba9f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<shared_ptr<WasmWrapperHandle>>::__Cr_dtor_7d541(
            this as *mut __Cr___optional_destruct_base_85709<shared_ptr<WasmWrapperHandle>>,
        );
    }
}

impl __optional_storage_base_unique_ptr_Duration {
    #[inline]
    pub unsafe fn __Cr_dtor_9e667(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_Duration>::__Cr_dtor_f077d(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_Duration>,
        );
    }
}

impl __optional_storage_base_unique_ptr_Instant {
    #[inline]
    pub unsafe fn __Cr_dtor_4c334(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_Instant>::__Cr_dtor_bc214(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_Instant>,
        );
    }
}

impl __optional_storage_base_unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn __Cr_dtor_1abb6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_ParsedDate>::__Cr_dtor_08e90(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_ParsedDate>,
        );
    }
}

impl __optional_storage_base_unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_67e70(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_ParsedDateTime>::__Cr_dtor_174fd(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_ParsedDateTime>,
        );
    }
}

impl __optional_storage_base_unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_eb40b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_ParsedZonedDateTime>::__Cr_dtor_f64df(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_ParsedZonedDateTime>,
        );
    }
}

impl __optional_storage_base_unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn __Cr_dtor_b4877(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_PlainDate>::__Cr_dtor_25296(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_PlainDate>,
        );
    }
}

impl __optional_storage_base_unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_e4da8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_PlainDateTime>::__Cr_dtor_e6bca(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_PlainDateTime>,
        );
    }
}

impl __optional_storage_base_unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn __Cr_dtor_d7a26(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_PlainMonthDay>::__Cr_dtor_3876c(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_PlainMonthDay>,
        );
    }
}

impl __optional_storage_base_unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn __Cr_dtor_c8642(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_PlainTime>::__Cr_dtor_2ae5e(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_PlainTime>,
        );
    }
}

impl __optional_storage_base_unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn __Cr_dtor_8f621(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_PlainYearMonth>::__Cr_dtor_35a9b(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_PlainYearMonth>,
        );
    }
}

impl __optional_storage_base_unique_ptr_Provider {
    #[inline]
    pub unsafe fn __Cr_dtor_c5854(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_Provider>::__Cr_dtor_0da37(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_Provider>,
        );
    }
}

impl __optional_storage_base_unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_41007(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<unique_ptr_ZonedDateTime>::__Cr_dtor_ce481(
            this as *mut __Cr___optional_destruct_base_85709<unique_ptr_ZonedDateTime>,
        );
    }
}

impl __optional_storage_base_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_NativeModule_ref(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<weak_ptr<NativeModule>>::new_shared_ptr_NativeModule_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78fc8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<weak_ptr<NativeModule>>::__Cr_dtor_bf371(
            this as *mut __Cr___optional_destruct_base_85709<weak_ptr<NativeModule>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_weak_ptr_NativeModule(this: *mut Self, __args: *mut weak_ptr<NativeModule>) {
        __construct_at_d5dd(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_2bbf(this: *mut Self, __opt: *mut __optional_move_base_weak_ptr_NativeModule_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_weak_ptr_NativeModule(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_Disambiguation {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_33605(p1: in_place_t, p2: Disambiguation_Value) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<temporal_rs_Disambiguation>::__Cr_new_Value_in_place_t_Value_ref_132_ba376(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_DisplayCalendar {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_f6f35(p1: in_place_t, p2: DisplayCalendar_Value) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<temporal_rs_DisplayCalendar>::__Cr_new_Value_in_place_t_Value_ref_132_a6709(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_DisplayOffset {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_7d988(p1: in_place_t, p2: DisplayOffset_Value) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<temporal_rs_DisplayOffset>::__Cr_new_Value_in_place_t_Value_ref_132_c0821(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_DisplayTimeZone {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_ce868(p1: in_place_t, p2: DisplayTimeZone_Value) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<temporal_rs_DisplayTimeZone>::__Cr_new_Value_in_place_t_Value_ref_132_e634c(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_OffsetDisambiguation {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_b53d5(p1: in_place_t, p2: OffsetDisambiguation_Value) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<temporal_rs_OffsetDisambiguation>::__Cr_new_Value_in_place_t_Value_ref_132_c82d7(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_OwnedRelativeTo {
    #[inline]
    pub unsafe fn new_in_place_t_OwnedRelativeTo_ref(p1: in_place_t, p2: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<temporal_rs_OwnedRelativeTo>::new_OwnedRelativeTo(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1e2af(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<temporal_rs_OwnedRelativeTo>::__Cr_dtor_14efa(
            this as *mut __Cr___optional_destruct_base_85709<temporal_rs_OwnedRelativeTo>,
        );
    }
}

impl __optional_storage_base_Unit {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_a29e9(p1: in_place_t, p2: Unit_Value) -> Self {
        Self {
            base:
                __Cr___optional_destruct_base_48189::<temporal_rs_Unit>::__Cr_new_Value_in_place_t_Value_ref_132_cef3e(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_Value {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_bdbaf(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<u32>::__Cr_new_i32_in_place_t_i32_ref_132_7ce69(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_f93e0(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<u32>::__Cr_new_usize_in_place_t_usize_ref_132_5b97b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __construct_Unit_ref(this: *mut Self, __args: temporal_rs_Unit) {
        __construct_at_Value_Unit_ref_Value_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_i32_i32_ref_163_13e32(this: *mut Self, __args: i32) {
        __construct_at_u32_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_Unit_ref(
        this: *mut Self,
        __opt: *const __Cr_optional_15d95<temporal_rs_Unit>,
    ) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__construct_Unit_ref(
                this,
                *__optional_storage_base_Unit::__Cr___get_const_c6d5b(&raw const (*__opt).base.base.base.base.base),
            );
        }
    }
}

impl __optional_storage_base_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_in_place_t_f64_ref(p1: in_place_t, p2: f64) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<usize>::new_f64(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_t_isize_ref(p1: in_place_t, p2: isize) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<usize>::new_isize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_4424d(p1: in_place_t, p2: u32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<usize>::__Cr_new_u32_in_place_t_u32_ref_132_9c8c4(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_i32_i32_ref_163_4bb84(this: *mut Self, __args: i32) {
        __construct_at_usize_i32_usize_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_u32(this: *mut Self, __args: u32) {
        __construct_at_usize_u32_usize_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_u32(this: *mut Self, __opt: *mut __Cr_optional_15d95<u32>) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__construct_u32(
                this,
                *__optional_storage_base_Value::__Cr___get_cdaef(__opt as *mut __optional_storage_base_Value),
            );
        }
    }
}

impl __optional_storage_base_MicrotasksScope {
    #[inline]
    pub unsafe fn __Cr_dtor_2ca4e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MicrotasksScope>::__Cr_dtor_b5a7a(
            this as *mut __Cr___optional_destruct_base_85709<MicrotasksScope>,
        );
    }
}

impl __Cr___optional_storage_base_FunctionRef_fn_6a5e4 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_5593c(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<base_FunctionRef_fn_4e4b8>::__Cr_new_Lambda_ref_in_place_t_Lambda_ref_132_f5ff2(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __Cr___optional_storage_base_FunctionRef_fn_38946 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_52d44(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<base_FunctionRef_fn_84929>::__Cr_new_Lambda_ref_in_place_t_Lambda_ref_132_381f6(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_MutexGuard {
    #[inline]
    pub unsafe fn new_in_place_t_MutexGuard_ref(p1: in_place_t, p2: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<LockGuard<Mutex>>::new_MutexGuard(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_Mutex_ptr_ref(p1: in_place_t, p2: *mut Mutex) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<LockGuard<Mutex>>::new_Mutex_ptr(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e97b0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<LockGuard<Mutex>>::__Cr_dtor_b8c0f(
            this as *mut __Cr___optional_destruct_base_85709<LockGuard<Mutex>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Mutex_ref(this: *mut Self, __args: *mut Mutex) {
        __construct_at_MutexGuard_eeaf(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_RecursiveMutexGuard {
    #[inline]
    pub unsafe fn __Cr_dtor_9f459(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<LockGuard<RecursiveMutex>>::__Cr_dtor_a38e0(
            this as *mut __Cr___optional_destruct_base_85709<LockGuard<RecursiveMutex>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_RecursiveMutex_ptr(this: *mut Self, __args: *mut RecursiveMutex) {
        __construct_at_d084(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_destruct_base_SmallVector_ValueNode_ptr_8_0::ctor_SmallVector_ValueNode_ptr_8(
            this as *mut __optional_destruct_base_SmallVector_ValueNode_ptr_8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0b7d(this: *mut Self) {
        __optional_destruct_base_SmallVector_ValueNode_ptr_8_0::__Cr_dtor_c3c24(
            this as *mut __optional_destruct_base_SmallVector_ValueNode_ptr_8_0,
        );
    }
}

impl __optional_storage_base_SideEffectCheckScope {
    #[inline]
    pub unsafe fn __Cr_dtor_e9f0a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SideEffectCheckScope>::__Cr_dtor_186b4(
            this as *mut __Cr___optional_destruct_base_85709<SideEffectCheckScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_fef40(
        this: *mut Self,
        __args: *mut crate::include::v8_isolate::Isolate,
    ) {
        __construct_at_9de6(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_258e {
    #[inline]
    pub unsafe fn __Cr_dtor_367f6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SweepingOnMutatorThreadForGlobalHandlesScope>::__Cr_dtor_ec207(
            this as *mut __Cr___optional_destruct_base_85709<SweepingOnMutatorThreadForGlobalHandlesScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Isolate_ref(this: *mut Self, __args: *mut Isolate) {
        __construct_at_1358(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ae9d {
    #[inline]
    pub unsafe fn __Cr_dtor_37314(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<WeakProcessingForGlobalHandlesScope>::__Cr_dtor_c7021(
            this as *mut __Cr___optional_destruct_base_85709<WeakProcessingForGlobalHandlesScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_TracedHandles_ref(this: *mut Self, __args: *mut TracedHandles) {
        __construct_at_0fdf(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_AllocationCounter {
    #[inline]
    pub unsafe fn __Cr_dtor_d0b01(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<AllocationCounter>::__Cr_dtor_2bc80(
            this as *mut __Cr___optional_destruct_base_85709<AllocationCounter>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_2c4c7(this: *mut Self) {
        __construct_at_fb5c(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_AllowReindexScope {
    #[inline]
    pub unsafe fn __Cr_dtor_fcc89(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<AllowReindexScope>::__Cr_dtor_37481(
            this as *mut __Cr___optional_destruct_base_85709<AllowReindexScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_i32_ptr(this: *mut Self, __args: *mut i32) {
        __construct_at_dd38(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_HeritageParsingScope {
    #[inline]
    pub unsafe fn __Cr_dtor_d7460(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ClassScope_HeritageParsingScope>::__Cr_dtor_22f02(
            this as *mut __Cr___optional_destruct_base_85709<ClassScope_HeritageParsingScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ClassScope_ptr(this: *mut Self, __args: *mut ClassScope) {
        __construct_at_e18f(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CompactionSpace {
    #[inline]
    pub unsafe fn __Cr_dtor_da521(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CompactionSpace>::__Cr_dtor_4c50e(
            this as *mut __Cr___optional_destruct_base_85709<CompactionSpace>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Heap_ptr_cf59(
        this: *mut Self,
        __args: *mut Heap,
        __args_2: AllocationSpace,
        __args_3: Executability,
        __args_4: CompactionSpaceKind,
        __args_5: CompactionSpace_DestinationHeap,
    ) {
        __construct_at_CompactionSpace_0196(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DirectHandle_Map {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_Map_ref(p1: in_place_t, p2: Handle<Map>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<DirectHandle<Map>>::new_Handle_Map_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_DisableTemporaryObjectTracking {
    #[inline]
    pub unsafe fn __Cr_dtor_d0eda(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<DisableTemporaryObjectTracking>::__Cr_dtor_d213d(
            this as *mut __Cr___optional_destruct_base_85709<DisableTemporaryObjectTracking>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Debug_ptr_Debug_ptr_ref_163_e0639(this: *mut Self, __args: *mut Debug) {
        __construct_at_4acd(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DisallowJavascriptExecution {
    #[inline]
    pub unsafe fn __Cr_dtor_47dba(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<DisallowJavascriptExecution>::__Cr_dtor_748b5(
            this as *mut __Cr___optional_destruct_base_85709<DisallowJavascriptExecution>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_517d8(this: *mut Self) {
        __construct_at_3d78(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_4047 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b9fe(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<DisallowSideEffectsInInterruptHandler>::__Cr_dtor_bc3cc(
            this as *mut __Cr___optional_destruct_base_85709<DisallowSideEffectsInInterruptHandler>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_07b6d(this: *mut Self, __args: *mut Isolate) {
        __construct_at_b981(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_EmbedderStackStateScope {
    #[inline]
    pub unsafe fn __Cr_dtor_03e9b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<EmbedderStackStateScope>::__Cr_dtor_fcfc3(
            this as *mut __Cr___optional_destruct_base_85709<EmbedderStackStateScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Heap_ptr_8b9b(
        this: *mut Self,
        __args: *mut Heap,
        __args_2: EmbedderStackStateOrigin,
        __args_3: EmbedderStackState,
    ) {
        __construct_at_99b4(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_FastJsonStringifier_u16 {
    #[inline]
    pub unsafe fn __Cr_dtor_0df4c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<FastJsonStringifier<u16>>::__Cr_dtor_b5e14(
            this as *mut __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_407b0(this: *mut Self, __args: *mut Isolate) {
        __construct_at_6011(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_GlobalSafepointScope {
    #[inline]
    pub unsafe fn __Cr_dtor_4c90e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<GlobalSafepointScope>::__Cr_dtor_88d5d(
            this as *mut __Cr___optional_destruct_base_85709<GlobalSafepointScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_ca21f(this: *mut Self, __args: *mut Isolate) {
        __construct_at_251e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn __Cr_dtor_55b5c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<IgnoreLocalGCRequests>::__Cr_dtor_8915d(
            this as *mut __Cr___optional_destruct_base_85709<IgnoreLocalGCRequests>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Heap_ptr_Heap_ptr_ref_163_316c4(this: *mut Self, __args: *mut Heap) {
        __construct_at_fa3e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ExceptionScope {
    #[inline]
    pub unsafe fn __Cr_dtor_8bd54(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Isolate_ExceptionScope>::__Cr_dtor_b46b8(
            this as *mut __Cr___optional_destruct_base_85709<Isolate_ExceptionScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_30580(this: *mut Self, __args: *mut Isolate) {
        __construct_at_ExceptionScope_dc56(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_IsolateSafepointScope {
    #[inline]
    pub unsafe fn ctor_in_place_t_IsolateSafepointScope_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut IsolateSafepointScope,
    ) {
        __Cr___optional_destruct_base_85709::<IsolateSafepointScope>::ctor_IsolateSafepointScope(
            this as *mut __Cr___optional_destruct_base_85709<IsolateSafepointScope>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_28a69(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<IsolateSafepointScope>::__Cr_dtor_930c8(
            this as *mut __Cr___optional_destruct_base_85709<IsolateSafepointScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Heap_ptr_Heap_ptr_ref_163_1dc95(this: *mut Self, __args: *mut Heap) {
        __construct_at_2e35(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_LinearAreaOriginalData {
    #[inline]
    pub unsafe fn __Cr_dtor_d83ae(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<LinearAreaOriginalData>::__Cr_dtor_35216(
            this as *mut __Cr___optional_destruct_base_85709<LinearAreaOriginalData>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_2ffb4(this: *mut Self) {
        __construct_at_c6ea(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_MainAllocator {
    #[inline]
    pub unsafe fn __Cr_dtor_7ec36(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_dtor_a4c18(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
    }

    #[inline]
    pub unsafe fn __construct_d51e(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut OldSpace,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        __construct_at_MainAllocator_5f89(&raw mut (*this).base.__val_, __args, __args_2, __args_3, __args_4);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_03f1(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut SpaceWithLinearArea,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        __construct_at_MainAllocator_b87b(&raw mut (*this).base.__val_, __args, __args_2, __args_3, __args_4);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Local {
    #[inline]
    pub unsafe fn __Cr_dtor_b1278(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MarkingWorklists_Local>::__Cr_dtor_fae25(
            this as *mut __Cr___optional_destruct_base_85709<MarkingWorklists_Local>,
        );
    }

    #[inline]
    pub unsafe fn __construct_MarkingWorklists_ptr(this: *mut Self, __args: *mut MarkingWorklists) {
        __construct_at_Local_a39b(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_MaybeDirectHandle_JSArray {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_JSArray_ref(p1: in_place_t, p2: Handle<JSArray>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<MaybeDirectHandle<JSArray>>::new_Handle_JSArray(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_DirectHandle_JSArray_ref(p1: in_place_t, p2: DirectHandle<JSArray>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<MaybeDirectHandle<JSArray>>::new_DirectHandle_JSArray(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_MaybeDirectHandle_String_ {
    #[inline]
    pub unsafe fn new_in_place_t_MaybeHandle_String__ref(p1: in_place_t, p2: MaybeHandle<String_>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<MaybeDirectHandle<String_>>::new_MaybeHandle_String_(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_MemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryChunkAllocationResult_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __Cr___optional_destruct_base_85709::<MemoryAllocator_MemoryChunkAllocationResult>::ctor_MemoryChunkAllocationResult(this as *mut __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8cedb(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MemoryAllocator_MemoryChunkAllocationResult>::__Cr_dtor_27619(
            this as *mut __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>,
        );
    }

    #[inline]
    pub unsafe fn __construct_MemoryChunkAllocationResult(
        this: *mut Self,
        __args: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __construct_at_dc86(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __assign_from_92b6(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                MemoryAllocator_MemoryChunkAllocationResult::op_assign(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<MemoryAllocator_MemoryChunkAllocationResult>::__Cr_reset_d6226(
                this as *mut __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>,
            );
        } else {
            Self::__construct_MemoryChunkAllocationResult(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_PooledVirtualMemory {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledVirtualMemory_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __Cr___optional_destruct_base_85709::<MemoryPool_PooledVirtualMemory>::ctor_PooledVirtualMemory(
            this as *mut __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_77cb0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MemoryPool_PooledVirtualMemory>::__Cr_dtor_f9233(
            this as *mut __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory>,
        );
    }
}

impl __optional_storage_base_OFStream {
    #[inline]
    pub unsafe fn __Cr_dtor_a643d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<OFStream>::__Cr_dtor_0f528(
            this as *mut __Cr___optional_destruct_base_85709<OFStream>,
        );
    }

    #[inline]
    pub unsafe fn __construct__IO_FILE_ptr_ref(this: *mut Self, __args: *mut _IO_FILE) {
        __construct_at_OFStream_d79c(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn __Cr_dtor_08318(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<OptionalTimedHistogramScope>::__Cr_dtor_f6a79(
            this as *mut __Cr___optional_destruct_base_85709<OptionalTimedHistogramScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_69c8(
        this: *mut Self,
        __args: *mut TimedHistogram,
        __args_2: *mut Isolate,
        __args_3: OptionalTimedHistogramScopeMode,
    ) {
        __construct_at_e5ed(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ParkedMutexGuard {
    #[inline]
    pub unsafe fn __Cr_dtor_76698(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ParkedMutexGuard>::__Cr_dtor_cc2b1(
            this as *mut __Cr___optional_destruct_base_85709<ParkedMutexGuard>,
        );
    }

    #[inline]
    pub unsafe fn __construct_LocalIsolate_ptr_Mutex_ptr(
        this: *mut Self,
        __args: *mut LocalIsolate,
        __args_2: *mut Mutex,
    ) {
        __construct_at_ParkedMutexGuard_0167(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DisallowGarbageCollection {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t) -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::new_in_place_t_132(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_c7b76(this: *mut Self) {
        __construct_at_5603(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_PooledPage {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledPage_ref(this: *mut Self, p1: in_place_t, p2: *mut PooledPage) {
        __Cr___optional_destruct_base_85709::<PooledPage>::ctor_PooledPage(
            this as *mut __Cr___optional_destruct_base_85709<PooledPage>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1ef48(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<PooledPage>::__Cr_dtor_4a965(
            this as *mut __Cr___optional_destruct_base_85709<PooledPage>,
        );
    }
}

impl __optional_storage_base_RwxMemoryWriteScope {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i8_array_ref_224af(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<RwxMemoryWriteScope>::new_i8_array_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8b464(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<RwxMemoryWriteScope>::__Cr_dtor_add5f(
            this as *mut __Cr___optional_destruct_base_85709<RwxMemoryWriteScope>,
        );
    }
}

impl __optional_storage_base_SafepointScope {
    #[inline]
    pub unsafe fn __Cr_dtor_9de38(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SafepointScope>::__Cr_dtor_62ffb(
            this as *mut __Cr___optional_destruct_base_85709<SafepointScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Isolate_ptr_f5e1(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: GlobalSafepointForSharedSpaceIsolateTag,
    ) {
        __construct_at_SafepointScope_0c45(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn __Cr_dtor_1acba(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SetCurrentIsolateScope>::__Cr_dtor_a6607(
            this as *mut __Cr___optional_destruct_base_85709<SetCurrentIsolateScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_cc1b7(this: *mut Self, __args: *mut Isolate) {
        __construct_at_924c(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_099c {
    #[inline]
    pub unsafe fn __Cr_dtor_d1832(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SharedObjectConditionalSafePublishGuard>::__Cr_dtor_21449(
            this as *mut __Cr___optional_destruct_base_85709<SharedObjectConditionalSafePublishGuard>,
        );
    }

    #[inline]
    pub unsafe fn __construct_HeapObject_ptr_AllocationType(
        this: *mut Self,
        __args: *mut HeapObject,
        __args_2: AllocationType,
    ) {
        __construct_at_2367(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_StdoutStream {
    #[inline]
    pub unsafe fn __Cr_dtor_31044(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<StdoutStream>::__Cr_dtor_6347d(
            this as *mut __Cr___optional_destruct_base_85709<StdoutStream>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_e2e21(this: *mut Self) {
        __construct_at_StdoutStream_StdoutStream_ptr(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_FlatContent {
    #[inline]
    pub unsafe fn new_in_place_t_FlatContent_ref(p1: in_place_t, p2: *mut String__FlatContent) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<String__FlatContent>::new_FlatContent(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_SuppressDebug {
    #[inline]
    pub unsafe fn __Cr_dtor_a1c4a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SuppressDebug>::__Cr_dtor_e2270(
            this as *mut __Cr___optional_destruct_base_85709<SuppressDebug>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Debug_ptr_Debug_ptr_ref_163_bdf76(this: *mut Self, __args: *mut Debug) {
        __construct_at_SuppressDebug_2444(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_20db {
    #[inline]
    pub unsafe fn new_in_place_t_Tagged_GlobalDictionary_ref(
        p1: in_place_t,
        p2: internal_Tagged_c3d49<GlobalDictionary>,
    ) -> Self {
        Self { base: __optional_destruct_base_f98b::new_Tagged_GlobalDictionary(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_JitPageReference {
    #[inline]
    pub unsafe fn new_in_place_t_JitPageReference_ref(
        p1: in_place_t,
        p2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<ThreadIsolation_JitPageReference>::new_JitPageReference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2dbcc(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ThreadIsolation_JitPageReference>::__Cr_dtor_efea0(
            this as *mut __Cr___optional_destruct_base_85709<ThreadIsolation_JitPageReference>,
        );
    }

    #[inline]
    pub unsafe fn __construct_JitPageReference(this: *mut Self, __args: *mut ThreadIsolation_JitPageReference) {
        __construct_at_JitPageReference_e7c9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_58ab(this: *mut Self, __opt: *mut __optional_move_base_JitPageReference_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_JitPageReference(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_TimedHistogramScope {
    #[inline]
    pub unsafe fn __Cr_dtor_e406b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<TimedHistogramScope>::__Cr_dtor_94aca(
            this as *mut __Cr___optional_destruct_base_85709<TimedHistogramScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_e0d2(this: *mut Self, __args: *mut TimedHistogram, __args_2: *mut Isolate) {
        __construct_at_ba6e(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_TimedHistogram_ptr(this: *mut Self, __args: *mut TimedHistogram) {
        __construct_at_1764(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_UnparkedScope {
    #[inline]
    pub unsafe fn __Cr_dtor_dc9f2(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<UnparkedScope>::__Cr_dtor_7e345(
            this as *mut __Cr___optional_destruct_base_85709<UnparkedScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_LocalIsolate_ptr(this: *mut Self, __args: *mut LocalIsolate) {
        __construct_at_UnparkedScope_c0e2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_VariableProxy_ptr {
    #[inline]
    pub unsafe fn new_in_place_t_mutrtcvoid_ref(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*mut VariableProxy>::new_mutrtcvoid(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_VirtualMemory {
    #[inline]
    pub unsafe fn ctor_in_place_t_VirtualMemory_ref(this: *mut Self, p1: in_place_t, p2: *mut VirtualMemory) {
        __Cr___optional_destruct_base_85709::<VirtualMemory>::ctor_VirtualMemory(
            this as *mut __Cr___optional_destruct_base_85709<VirtualMemory>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e661d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<VirtualMemory>::__Cr_dtor_125f0(
            this as *mut __Cr___optional_destruct_base_85709<VirtualMemory>,
        );
    }

    #[inline]
    pub unsafe fn __construct_VirtualMemory(this: *mut Self, __args: *mut VirtualMemory) {
        __construct_at_VirtualMemory_ee11(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Zone {
    #[inline]
    pub unsafe fn __Cr_dtor_8ce36(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Zone>::__Cr_dtor_01e0f(
            this as *mut __Cr___optional_destruct_base_85709<Zone>,
        );
    }

    #[inline]
    pub unsafe fn __construct_7f61(this: *mut Self, __args: *mut AccountingAllocator, __args_2: *const [i8; 22]) {
        __construct_at_Zone_b0d4(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneMap_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_8331a(this: *mut Self) {
        __optional_destruct_base_ZoneMap_i32_i32_0::__Cr_dtor_9434c(
            this as *mut __optional_destruct_base_ZoneMap_i32_i32_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Zone_ptr_ref_Zone_ptr_ref_163_d9eb5(this: *mut Self, __args: *mut Zone) {
        __construct_at_ZoneMap_i32_i32_7aac(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_ZoneMap_i32_i32(this: *mut Self, __args: *mut internal_ZoneMap_10317<i32, i32>) {
        __construct_at_ZoneMap_i32_i32_8102(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_1dba(this: *mut Self, __opt: *mut __optional_move_base_ZoneMap_i32_i32_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_ZoneMap_i32_i32(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_BytecodeOffsetIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_bfe3b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BytecodeOffsetIterator>::__Cr_dtor_ad62a(
            this as *mut __Cr___optional_destruct_base_85709<BytecodeOffsetIterator>,
        );
    }

    #[inline]
    pub unsafe fn __construct_cc27(this: *mut Self, __args: Handle<TrustedByteArray>, __args_2: Handle<BytecodeArray>) {
        __construct_at_681d(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TFDataAndPipeline {
    #[inline]
    pub unsafe fn __Cr_dtor_7ac2f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CodeAssemblerCompilationJob_TFDataAndPipeline>::__Cr_dtor_d5538(
            this as *mut __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline>,
        );
    }

    #[inline]
    pub unsafe fn __construct_eb24(this: *mut Self, __args: *mut CodeAssemblerTurboshaftCompilationJob) {
        __construct_at_d1a3(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ElementAccessInfo {
    #[inline]
    pub unsafe fn ctor_in_place_t_ElementAccessInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut ElementAccessInfo) {
        __Cr___optional_destruct_base_85709::<ElementAccessInfo>::ctor_ElementAccessInfo(
            this as *mut __Cr___optional_destruct_base_85709<ElementAccessInfo>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base_PipelineState {
    #[inline]
    pub unsafe fn ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __Cr___optional_destruct_base_85709::<PipelineCompilationJob_PipelineState>::ctor_Isolate_ptr_ref_8d8a(
            this as *mut __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState>,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_acb37(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<PipelineCompilationJob_PipelineState>::__Cr_dtor_74e24(
            this as *mut __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState>,
        );
    }
}

impl __optional_storage_base_2587 {
    #[inline]
    pub unsafe fn __Cr_dtor_4eca7(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_ee4f>>::__Cr_dtor_05da1(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ee4f>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_f140(this: *mut Self, __args: *mut Assembler_ee4f, __args_2: *mut Block) {
        __construct_at_1c79(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_493c {
    #[inline]
    pub unsafe fn __Cr_dtor_94406(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_18f2>>::__Cr_dtor_e4fb8(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_18f2>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_4a61(this: *mut Self, __args: *mut Assembler_GraphVisitor_18f2, __args_2: *mut Block) {
        __construct_at_c152(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_aa5e {
    #[inline]
    pub unsafe fn __Cr_dtor_d334a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_a18e>>::__Cr_dtor_61e3e(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a18e>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_46be(this: *mut Self, __args: *mut Assembler_GraphVisitor_a18e, __args_2: *mut Block) {
        __construct_at_809d(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_56c2 {
    #[inline]
    pub unsafe fn __Cr_dtor_53ec0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_81c9>>::__Cr_dtor_60be6(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_81c9>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8480(this: *mut Self, __args: *mut Assembler_GraphVisitor_81c9, __args_2: *mut Block) {
        __construct_at_6987(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_180a {
    #[inline]
    pub unsafe fn __Cr_dtor_b8da3(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_83cf>>::__Cr_dtor_1bbfb(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_83cf>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_e0d3(this: *mut Self, __args: *mut Assembler_GraphVisitor_83cf, __args_2: *mut Block) {
        __construct_at_00fa(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_e8b9 {
    #[inline]
    pub unsafe fn __Cr_dtor_dc84c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_0103>>::__Cr_dtor_bfc77(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0103>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_b06b(this: *mut Self, __args: *mut Assembler_GraphVisitor_0103, __args_2: *mut Block) {
        __construct_at_35b2(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ede1 {
    #[inline]
    pub unsafe fn __Cr_dtor_b4a14(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>::__Cr_dtor_f69e0(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_67d2(this: *mut Self, __args: *mut Assembler_GraphVisitor_ba3d, __args_2: *mut Block) {
        __construct_at_10d9(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_14f6 {
    #[inline]
    pub unsafe fn __Cr_dtor_d8249(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_23d7>>::__Cr_dtor_af8eb(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_23d7>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ad61(this: *mut Self, __args: *mut Assembler_GraphVisitor_23d7, __args_2: *mut Block) {
        __construct_at_5d10(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_19db {
    #[inline]
    pub unsafe fn __Cr_dtor_1cd6a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_e513>>::__Cr_dtor_70440(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_e513>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_c0f7(this: *mut Self, __args: *mut Assembler_GraphVisitor_e513, __args_2: *mut Block) {
        __construct_at_a734(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_1ff5 {
    #[inline]
    pub unsafe fn __Cr_dtor_b0662(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_8128>>::__Cr_dtor_7d3cd(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_8128>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_914c(this: *mut Self, __args: *mut Assembler_GraphVisitor_8128, __args_2: *mut Block) {
        __construct_at_c09c(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_5e5b {
    #[inline]
    pub unsafe fn __Cr_dtor_93dc6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_9720>>::__Cr_dtor_90988(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9720>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_d5c3(this: *mut Self, __args: *mut Assembler_GraphVisitor_9720, __args_2: *mut Block) {
        __construct_at_1507(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_04ff {
    #[inline]
    pub unsafe fn __Cr_dtor_1296e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_0a00>>::__Cr_dtor_33238(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0a00>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_66ff(this: *mut Self, __args: *mut Assembler_GraphVisitor_0a00, __args_2: *mut Block) {
        __construct_at_057f(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_c663 {
    #[inline]
    pub unsafe fn __Cr_dtor_1f9ed(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_5b86>>::__Cr_dtor_3e0eb(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_5b86>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_1e42(this: *mut Self, __args: *mut Assembler_GraphVisitor_5b86, __args_2: *mut Block) {
        __construct_at_657c(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_b01d {
    #[inline]
    pub unsafe fn __Cr_dtor_ebbf9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>::__Cr_dtor_db09f(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_9768(this: *mut Self, __args: *mut Assembler_GraphVisitor_9ab6, __args_2: *mut Block) {
        __construct_at_1027(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_199b {
    #[inline]
    pub unsafe fn __Cr_dtor_1313c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_1865>>::__Cr_dtor_fa794(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1865>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_2869(this: *mut Self, __args: *mut Assembler_GraphVisitor_1865, __args_2: *mut Block) {
        __construct_at_e22d(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_342b {
    #[inline]
    pub unsafe fn __Cr_dtor_54408(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>::__Cr_dtor_7af64(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_81c5(this: *mut Self, __args: *mut Assembler_GraphVisitor_7bc5, __args_2: *mut Block) {
        __construct_at_5081(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_b777 {
    #[inline]
    pub unsafe fn __Cr_dtor_117f6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_46d9>>::__Cr_dtor_8f73b(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_46d9>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8b8e(this: *mut Self, __args: *mut Assembler_GraphVisitor_46d9, __args_2: *mut Block) {
        __construct_at_145b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_14db {
    #[inline]
    pub unsafe fn __Cr_dtor_f786a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>::__Cr_dtor_f875b(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_590a(this: *mut Self, __args: *mut Assembler_GraphVisitor_c1bf, __args_2: *mut Block) {
        __construct_at_0e6b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_b4dd {
    #[inline]
    pub unsafe fn __Cr_dtor_a3c87(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_242c>>::__Cr_dtor_7a0a6(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_242c>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_831a(this: *mut Self, __args: *mut Assembler_GraphVisitor_242c, __args_2: *mut Block) {
        __construct_at_5bca(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_8566 {
    #[inline]
    pub unsafe fn __Cr_dtor_1ecdf(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_a13d>>::__Cr_dtor_4f770(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a13d>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_2e00(this: *mut Self, __args: *mut Assembler_GraphVisitor_a13d, __args_2: *mut Block) {
        __construct_at_2fad(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_291d {
    #[inline]
    pub unsafe fn __Cr_dtor_97fbe(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_c47c>>::__Cr_dtor_d3b8c(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c47c>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_e521(this: *mut Self, __args: *mut Assembler_GraphVisitor_c47c, __args_2: *mut Block) {
        __construct_at_9737(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_34d3 {
    #[inline]
    pub unsafe fn __Cr_dtor_92b87(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_bef9>>::__Cr_dtor_6e180(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_bef9>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_4299(this: *mut Self, __args: *mut Assembler_GraphVisitor_bef9, __args_2: *mut Block) {
        __construct_at_9b91(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_98fc {
    #[inline]
    pub unsafe fn __Cr_dtor_93fbf(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>::__Cr_dtor_681d9(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_6653(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_WasmRevecReducer,
        __args_2: *mut Block,
    ) {
        __construct_at_f7a8(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_522f {
    #[inline]
    pub unsafe fn __Cr_dtor_19d27(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>::__Cr_dtor_b6124(this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>);
    }

    #[inline]
    pub unsafe fn __construct_2f58(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_WasmShuffleReducer,
        __args_2: *mut Block,
    ) {
        __construct_at_fc5d(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_c5ad {
    #[inline]
    pub unsafe fn __Cr_dtor_3ba3b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor>>::__Cr_dtor_33e4a(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_45cb(this: *mut Self, __args: *mut Assembler_GraphVisitor, __args_2: *mut Block) {
        __construct_at_827a(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_287a {
    #[inline]
    pub unsafe fn __Cr_dtor_18b59(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>::__Cr_dtor_4ac39(this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>);
    }

    #[inline]
    pub unsafe fn __construct_266e(
        this: *mut Self,
        __args: *mut Assembler_ReschedulingReducer_GraphVisitor,
        __args_2: *mut Block,
    ) {
        __construct_at_aea9(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_1648 {
    #[inline]
    pub unsafe fn __Cr_dtor_270fb(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_9a5c>>::__Cr_dtor_92205(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_9a5c>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8d12(this: *mut Self, __args: *mut Assembler_9a5c, __args_2: *mut Block) {
        __construct_at_2e4c(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_MemoryAnalyzer {
    #[inline]
    pub unsafe fn __Cr_dtor_fbfbd(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MemoryAnalyzer>::__Cr_dtor_d228e(
            this as *mut __Cr___optional_destruct_base_85709<MemoryAnalyzer>,
        );
    }

    #[inline]
    pub unsafe fn __construct_PipelineData_ptr_845e(
        this: *mut Self,
        __args: *mut PipelineData,
        __args_2: *mut Zone,
        __args_3: *const Graph,
        __args_4: MemoryAnalyzer_AllocationFolding,
        __args_5: bool,
    ) {
        __construct_at_MemoryAnalyzer_c496(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_PipelineData {
    #[inline]
    pub unsafe fn __Cr_dtor_ae8e9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<PipelineData>::__Cr_dtor_142be(
            this as *mut __Cr___optional_destruct_base_85709<PipelineData>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ZoneStats_ptr_b092(
        this: *mut Self,
        __args: *mut ZoneStats,
        __args_2: TurboshaftPipelineKind,
        __args_3: *mut Isolate,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut AssemblerOptions,
        __args_6: i32,
    ) {
        __construct_at_PipelineData_e804(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_storage_base_Type_34614 {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Type_ref(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<Type>::new_Float64Type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_CodegenComponent {
    #[inline]
    pub unsafe fn __Cr_dtor_ccf8b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CodegenComponent>::__Cr_dtor_b150a(
            this as *mut __Cr___optional_destruct_base_85709<CodegenComponent>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_ZoneStats_ptr_ref_ZoneStats_ptr_ref_163_f373b(
        this: *mut Self,
        __args: *mut ZoneStats,
    ) {
        __construct_at_CodegenComponent_8785(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_GraphComponent {
    #[inline]
    pub unsafe fn __Cr_dtor_b66b1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<GraphComponent>::__Cr_dtor_1ef05(
            this as *mut __Cr___optional_destruct_base_85709<GraphComponent>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_ZoneStats_ptr_ref_ZoneStats_ptr_ref_163_2ba01(
        this: *mut Self,
        __args: *mut ZoneStats,
    ) {
        __construct_at_GraphComponent_60e5(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_ZoneWithName_graph_zone(this: *mut Self, __args: *mut ZoneWithName) {
        __construct_at_GraphComponent_cf36(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_InstructionComponent {
    #[inline]
    pub unsafe fn __Cr_dtor_9ce44(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<InstructionComponent>::__Cr_dtor_93cfc(
            this as *mut __Cr___optional_destruct_base_85709<InstructionComponent>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_ZoneStats_ptr_ZoneStats_ptr_ref_163_4d092(this: *mut Self, __args: *mut ZoneStats) {
        __construct_at_9ce4(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_RegisterComponent {
    #[inline]
    pub unsafe fn __Cr_dtor_11936(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<RegisterComponent>::__Cr_dtor_fb0a0(
            this as *mut __Cr___optional_destruct_base_85709<RegisterComponent>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_ZoneStats_ptr_ZoneStats_ptr_ref_163_3598a(this: *mut Self, __args: *mut ZoneStats) {
        __construct_at_4dd2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ContextScope {
    #[inline]
    pub unsafe fn __Cr_dtor_52d92(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_ContextScope>::__Cr_dtor_c12ac(
            this as *mut __Cr___optional_destruct_base_85709<BytecodeGenerator_ContextScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_43de(
        this: *mut Self,
        __args: *mut BytecodeGenerator,
        __args_2: *mut Scope,
        __args_3: Register,
    ) {
        __construct_at_ContextScope_2649(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CurrentScope {
    #[inline]
    pub unsafe fn __Cr_dtor_5da26(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_CurrentScope>::__Cr_dtor_01035(
            this as *mut __Cr___optional_destruct_base_85709<BytecodeGenerator_CurrentScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8318(this: *mut Self, __args: *mut BytecodeGenerator, __args_2: *mut Scope) {
        __construct_at_CurrentScope_13df(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_HoleCheckElisionScope {
    #[inline]
    pub unsafe fn __Cr_dtor_47c16(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_HoleCheckElisionScope>::__Cr_dtor_d228d(
            this as *mut __Cr___optional_destruct_base_85709<BytecodeGenerator_HoleCheckElisionScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_BytecodeGenerator_ptr(this: *mut Self, __args: *mut BytecodeGenerator) {
        __construct_at_e812(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_BasicBlockRef {
    #[inline]
    pub unsafe fn ctor_in_place_t_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, p2: *mut BasicBlockRef) {
        __Cr___optional_destruct_base_48189::<BasicBlockRef>::ctor_BasicBlockRef_ptr_ref(
            this as *mut __Cr___optional_destruct_base_48189<BasicBlockRef>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base_MaglevGraphLabellerScope {
    #[inline]
    pub unsafe fn __Cr_dtor_341e8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MaglevGraphLabellerScope>::__Cr_dtor_b2832(
            this as *mut __Cr___optional_destruct_base_85709<MaglevGraphLabellerScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_MaglevGraphLabeller_ptr(this: *mut Self, __args: *mut MaglevGraphLabeller) {
        __construct_at_acf8(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_LoopInfo {
    #[inline]
    pub unsafe fn ctor_in_place_t_LoopInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut MaglevLoopPeeler_LoopInfo) {
        __Cr___optional_destruct_base_85709::<MaglevLoopPeeler_LoopInfo>::ctor_LoopInfo(
            this as *mut __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_96be0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MaglevLoopPeeler_LoopInfo>::__Cr_dtor_eac95(
            this as *mut __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo>,
        );
    }
}

impl __optional_storage_base_Label {
    #[inline]
    pub unsafe fn __Cr_dtor_cccc5(this: *mut Self) {
        __optional_destruct_base_Label_0::__Cr_dtor_7f4c2(this as *mut __optional_destruct_base_Label_0);
    }

    #[inline]
    pub unsafe fn __construct_5375(
        this: *mut Self,
        __args: *mut SubgraphBase_3fd1_LabelForTrackingInterpreterFrameState,
    ) {
        __construct_at_Label_3b8b(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Constant_ptr_ref(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*mut ValueNode>::new_Float64Constant_ptr(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_CompileLazyTimingScope {
    #[inline]
    pub unsafe fn __Cr_dtor_b760a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CompileLazyTimingScope>::__Cr_dtor_1f1a8(
            this as *mut __Cr___optional_destruct_base_85709<CompileLazyTimingScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Counters_ptr_ref(this: *mut Self, __args: *mut Counters) {
        __construct_at_bc0d(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TraceFunctionExit {
    #[inline]
    pub unsafe fn __Cr_dtor_bfc82(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<LiftoffCompiler_TraceFunctionExit>::__Cr_dtor_248d1(
            this as *mut __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8be0(
        this: *mut Self,
        __args: *mut LiftoffCompiler,
        __args_2: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler,
    ) {
        __construct_at_354e(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CompilationEnv {
    #[inline]
    pub unsafe fn __Cr_dtor_42329(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CompilationEnv>::__Cr_dtor_9fc7c(
            this as *mut __Cr___optional_destruct_base_85709<CompilationEnv>,
        );
    }

    #[inline]
    pub unsafe fn __construct_CompilationEnv(this: *mut Self, __args: *mut CompilationEnv) {
        __construct_at_CompilationEnv_9f84(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ModuleWireBytes {
    #[inline]
    pub unsafe fn new_in_place_t_span_const_u8_ref(p1: in_place_t, p2: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<ModuleWireBytes>::new_span_const_u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_ValueType {
    #[inline]
    pub unsafe fn new_in_place_t_IndependentHeapType_ref(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<ValueType>::new_IndependentHeapType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_IndependentValueType_ref(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<ValueType>::new_IndependentValueType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_GeneratorRecursionScope {
    #[inline]
    pub unsafe fn __Cr_dtor_e9f7e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BodyGen_GeneratorRecursionScope>::__Cr_dtor_09e2a(
            this as *mut __Cr___optional_destruct_base_85709<BodyGen_GeneratorRecursionScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_BodyGen_ptr(this: *mut Self, __args: *mut BodyGen) {
        __construct_at_9ed0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_String16 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_6cfe3(this: *mut Self, p1: in_place_t, p2: *const String16) {
        __Cr___optional_destruct_base_85709::<String16>::__Cr_ctor_String16_ref_in_place_t_String16_ref_96_40521(
            this as *mut __Cr___optional_destruct_base_85709<String16>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_733d7(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __Cr___optional_destruct_base_85709::<String16>::ctor_String16(
            this as *mut __Cr___optional_destruct_base_85709<String16>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_b783c(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __Cr___optional_destruct_base_85709::<String16>::__Cr_ctor_String16_ref_in_place_t_String16_ref_96_5ac06(
            this as *mut __Cr___optional_destruct_base_85709<String16>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0d7d1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<String16>::__Cr_dtor_a8046(
            this as *mut __Cr___optional_destruct_base_85709<String16>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_String16_ref_String16_ref_163_114b3(this: *mut Self, __args: *const String16) {
        __construct_at_String16_4795(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_String16_ref_String16_ref_163_bd1d6(this: *mut Self, __args: *mut String16) {
        __construct_at_String16_3572(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_String16(this: *mut Self, __args: *mut String16) {
        __construct_at_String16_String16_String16_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from___optional_move_base_String16_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_String16_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_String16(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_Binary {
    #[inline]
    pub unsafe fn __Cr_dtor_7e0f8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Binary>::__Cr_dtor_486b7(
            this as *mut __Cr___optional_destruct_base_85709<Binary>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Binary(this: *mut Self, __args: *mut Binary) {
        __construct_at_Binary_Binary_Binary_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_GCCycle {
    #[inline]
    pub unsafe fn __construct_GCCycle_ref(this: *mut Self, __args: *const MetricRecorder_GCCycle) {
        __Cr___construct_at_T_T_43_8380b::<MetricRecorder_GCCycle>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_optional_Value {
    #[inline]
    pub unsafe fn __construct_optional_Unit_ref(this: *mut Self, __args: *const __Cr_optional_15d95<temporal_rs_Unit>) {
        __construct_at_optional_Value_6d31(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_optional_Unit_ref(
        this: *mut Self,
        __opt: *const __Cr_optional_15d95<__Cr_optional_15d95<temporal_rs_Unit>>,
    ) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__construct_optional_Unit_ref(
                this,
                __optional_storage_base_optional_Unit::__Cr___get_const_c6d5b(
                    &raw const (*__opt).base.base.base.base.base,
                ),
            );
        }
    }
}

impl __optional_storage_base_pair_Segment_CompactionResult {
    #[inline]
    pub unsafe fn __construct_Segment_ref_CompactionResult_ref(
        this: *mut Self,
        __args: SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
        __args_2: CompactibleExternalEntityTable_d881_CompactionResult,
    ) {
        __Cr___construct_at_T_T_T_43_4294d::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            CompactibleExternalEntityTable_d881_CompactionResult,
        >(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string_view {
    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_be238(this: *mut Self, __args: *mut basic_string<i8>) {
        __construct_at_string_view_62ca(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_vector_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __construct_vector_pair_fn_void_ptr_ref(
        this: *mut Self,
        __args: *mut __Cr_vector_pair_fn_void_ptr_13e9a,
    ) {
        __construct_at_cf63(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CollectionType {
    #[inline]
    pub unsafe fn __construct_i8(this: *mut Self, __args: i8) {
        __construct_at_u8_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_RandomNumberGenerator {
    #[inline]
    pub unsafe fn __construct_isize(this: *mut Self, __args: isize) {
        __construct_at_a8bb(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_FlagValue_i32_ref(this: *mut Self, __args: FlagValue<i32>) {
        __construct_at_8491(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_BitVector {
    #[inline]
    pub unsafe fn __Cr___construct_i32_Zone_ptr_ref_i32_ref_Zone_ptr_ref_163_f8a40(
        this: *mut Self,
        __args: i32,
        __args_2: *mut Zone,
    ) {
        __construct_at_BitVector_i32_72a0(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CpuFeatureScope {
    #[inline]
    pub unsafe fn __construct_0a48(this: *mut Self, __args: *mut LiftoffAssembler, __args_2: CpuFeature) {
        __construct_at_CpuFeatureScope_4096(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DisallowSandboxAccess {
    #[inline]
    pub unsafe fn __Cr___construct_i8_array_ref_i8_array_ref_163_544fe(this: *mut Self, __args: *const [i8; 31]) {
        __construct_at_c257(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_FeedbackNexus {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr_ref_9d4f(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Handle<FeedbackVector>,
        __args_3: FeedbackSlot,
    ) {
        __construct_at_FeedbackNexus_265e(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_HandlerTable {
    #[inline]
    pub unsafe fn __construct_Tagged_BytecodeArray(this: *mut Self, __args: internal_Tagged_c3d49<BytecodeArray>) {
        __construct_at_HandlerTable_2f6b(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DisallowHeapAccess {
    #[inline]
    pub unsafe fn __Cr___construct_163_d4c67(this: *mut Self) {
        __construct_at_ea8e(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_AllowHandleDereference {
    #[inline]
    pub unsafe fn __Cr___construct_163_b43e2(this: *mut Self) {
        __construct_at_b2f0(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ProfilingMigrationObserver {
    #[inline]
    pub unsafe fn __construct_Heap_ptr_ref_Heap_ptr_ref_163(this: *mut Self, __args: *mut Heap) {
        __construct_at_5968(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneList_bool {
    #[inline]
    pub unsafe fn __Cr___construct_i32_Zone_ptr_ref_i32_ref_Zone_ptr_ref_163_4bc88(
        this: *mut Self,
        __args: i32,
        __args_2: *mut Zone,
    ) {
        __construct_at_ZoneList_bool_f9b6(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneVector_pair_Variable_OpIndex {
    #[inline]
    pub unsafe fn __construct_4cf6(this: *mut Self, __args: *mut ZoneVector_pair_Variable_OpIndex) {
        __construct_at_b065(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_ZoneVector_pair_Variable_OpIndex(
        this: *mut Self,
        __args: *mut ZoneVector_pair_Variable_OpIndex,
    ) {
        __construct_at_250f(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_b6fa(this: *mut Self, __opt: *mut __optional_move_base_4c2e) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_ZoneVector_pair_Variable_OpIndex(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_ZoneVector_u8 {
    #[inline]
    pub unsafe fn __construct_u8_ptr_ref_e7a6(
        this: *mut Self,
        __args: *const u8,
        __args_2: *const u8,
        __args_3: *mut Zone,
    ) {
        __construct_at_ZoneVector_u8_7904(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneVector_ZoneVector_bool {
    #[inline]
    pub unsafe fn __Cr___construct_Zone_ptr_ref_Zone_ptr_ref_163_e0320(this: *mut Self, __args: *mut Zone) {
        __construct_at_7f07(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_BytecodeLivenessMap {
    #[inline]
    pub unsafe fn __construct_i32_Zone_ptr(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        __construct_at_dfe7(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_NodeOriginTable {
    #[inline]
    pub unsafe fn __construct_TFGraph_ptr(this: *mut Self, __args: *mut TFGraph) {
        __construct_at_NodeOriginTable_3b34(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_FixedOpIndexSidetable_Liveness {
    #[inline]
    pub unsafe fn __construct_FixedOpIndexSidetable_Liveness(this: *mut Self, __args: *mut FixedOpIndexSidetable<u8>) {
        __construct_at_9121(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_OpIndex {
    #[inline]
    pub unsafe fn __construct_V_Word32(this: *mut Self, __args: V<WordWithBits<32>>) {
        __construct_at_OpIndex_V_Word32_OpIndex_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_V_Word32(this: *mut Self, __opt: *mut optional_V_Word32) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__construct_V_Word32(
                this,
                *__optional_storage_base_V_Word32::__Cr___get_cdaef(__opt as *mut __optional_storage_base_V_Word32),
            );
        }
    }
}

impl __optional_storage_base_UseMap {
    #[inline]
    pub unsafe fn __construct_Graph_ref_Zone_ptr_ref(this: *mut Self, __args: *mut Graph, __args_2: *mut Zone) {
        __construct_at_UseMap_Graph_ref_d1bf(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_BuiltinComponent {
    #[inline]
    pub unsafe fn __construct_9e97(
        this: *mut Self,
        __args: *const CallDescriptor,
        __args_2: __Cr_optional_15d95<BytecodeHandlerData>,
    ) {
        __construct_at_BuiltinComponent_7654(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_b722 {
    #[inline]
    pub unsafe fn __construct_e7cd(this: *mut Self, __args: *const ZoneSet<tuple_ValueNode_ptr_i32>) {
        __construct_at_7b78(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_LoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn __construct_b66a(
        this: *mut Self,
        __args: *const LoopEffects,
        __args_2: *mut ZoneSet<*mut ValueNode>,
        __args_3: *mut KnownNodeAspects,
    ) {
        __construct_at_e4e6(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_storage_base_PendingSplice_a3966 {
    #[inline]
    pub unsafe fn __construct_PendingSplice(
        this: *mut Self,
        __args: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    ) {
        __construct_at_PendingSplice_a433(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_480e(this: *mut Self, __opt: *mut __Cr___optional_move_base_PendingSplice_0_1318e) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_PendingSplice(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_b81a(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_PendingSplice_0_255c0,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                MaglevReducer_PendingSplice::<MaglevGraphOptimizer>::op_assign(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<MaglevReducer_PendingSplice<MaglevGraphOptimizer>>::__Cr_reset_b960d(
                this as *mut __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphOptimizer>>,
            );
        } else {
            Self::__construct_PendingSplice(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn __construct_6294(this: *mut Self, __args: *mut MaglevGraphBuilder, __args_2: *mut ValueNode) {
        __construct_at_fb34(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_storage_base_Variable_cf16b {
    #[inline]
    pub unsafe fn __Cr___construct_i32_i32_ref_163_8d31f(this: *mut Self, __args: i32) {
        __construct_at_Variable_i32_Variable_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_FreezeCacheState {
    #[inline]
    pub unsafe fn __construct_LiftoffAssembler_ref(this: *mut Self, __args: *mut LiftoffAssembler) {
        __construct_at_FreezeCacheState_d325(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_79690(
        this: *mut Self,
        __opt: *mut __optional_move_base_string_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_string_string_ref_163_52ee5(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __Cr___optional_copy_base_def05<bool> {
    #[inline]
    pub unsafe fn __Cr_new_f35c9() -> Self { Self { base: __optional_storage_base_bool::__Cr_new_995cd() } }

    #[inline]
    pub unsafe fn new_in_place_t_bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: __optional_storage_base_bool::new_in_place_t_bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_9a4d9(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_bool::__Cr_new_in_place_t_i32_ref_aeb70(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<*const CompilationDependency> {
    #[inline]
    pub unsafe fn new_in_place_t_FieldConstnessDependency_ptr_ref(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_const_CompilationDependency_ptr::new_in_place_t_FieldConstnessDependency_ptr_ref(
                    p1, p2,
                ),
        }
    }
}

impl __Cr___optional_copy_base_def05<*const Operator> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_84cc3(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base_const_Operator_ptr::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_2159e(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedNoWri(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkCompressedNoWri(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedPointerkTaggedNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_4c1c7(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base_const_Operator_ptr::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_964de(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkCompressedNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedSi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedPointerkTaggedSi(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkWord32No(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedPointerkWord32No(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedPoint(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkCompressedPoint(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkCompressedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kCompressedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkCompressedPo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkTaggedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkCompressedPointerkTaggedPo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_storage_base_const_Operator_ptr::new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_copy_base_def05<f64> {
    #[inline]
    pub unsafe fn __Cr_new_a0dd2() -> Self { Self { base: __optional_storage_base_f64::__Cr_new_a4b26() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_217d1(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_f64::__Cr_new_in_place_t_i32_ref_0cc76(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<f32> {
    #[inline]
    pub unsafe fn __Cr_new_5e2f2() -> Self { Self { base: __optional_storage_base_f32::__Cr_new_0fcb0() } }
}

impl __Cr___optional_copy_base_def05<i32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_ebde1(p1: in_place_t, p2: u32) -> Self {
        Self { base: __Cr___optional_storage_base_Type_ba89e::__Cr_new_in_place_t_u32_ref_b0a24(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<isize> {
    #[inline]
    pub unsafe fn __Cr_new_ff8c1() -> Self { Self { base: __optional_storage_base_isize::__Cr_new_58ce2() } }
}

impl __Cr___optional_copy_base_def05<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_44779(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_optional_usize::__Cr_new_in_place_t_usize_ref_2c5d0(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_38302(p1: in_place_t, p2: Disambiguation_Value) -> Self {
        Self { base: __optional_storage_base_Disambiguation::__Cr_new_in_place_t_Value_ref_33605(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_82b45(p1: in_place_t, p2: DisplayCalendar_Value) -> Self {
        Self { base: __optional_storage_base_DisplayCalendar::__Cr_new_in_place_t_Value_ref_f6f35(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_bd920(p1: in_place_t, p2: DisplayOffset_Value) -> Self {
        Self { base: __optional_storage_base_DisplayOffset::__Cr_new_in_place_t_Value_ref_7d988(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_69eef(p1: in_place_t, p2: DisplayTimeZone_Value) -> Self {
        Self { base: __optional_storage_base_DisplayTimeZone::__Cr_new_in_place_t_Value_ref_ce868(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_3fbf5(p1: in_place_t, p2: OffsetDisambiguation_Value) -> Self {
        Self { base: __optional_storage_base_OffsetDisambiguation::__Cr_new_in_place_t_Value_ref_b53d5(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<temporal_rs_Unit> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_a1d95(p1: in_place_t, p2: Unit_Value) -> Self {
        Self { base: __optional_storage_base_Unit::__Cr_new_in_place_t_Value_ref_a29e9(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<u32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_71cd9(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_Value::__Cr_new_in_place_t_i32_ref_bdbaf(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_b396d(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_Value::__Cr_new_in_place_t_usize_ref_f93e0(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<usize> {
    #[inline]
    pub unsafe fn new_in_place_t_f64_ref(p1: in_place_t, p2: f64) -> Self {
        Self { base: __optional_storage_base_ElementOfImplCorpusType::new_in_place_t_f64_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_isize_ref(p1: in_place_t, p2: isize) -> Self {
        Self { base: __optional_storage_base_ElementOfImplCorpusType::new_in_place_t_isize_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_78feb(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_storage_base_ElementOfImplCorpusType::__Cr_new_in_place_t_u32_ref_4424d(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<base_FunctionRef_fn_4e4b8> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_bf974(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self { base: __Cr___optional_storage_base_FunctionRef_fn_6a5e4::__Cr_new_in_place_t_Lambda_ref_5593c(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<base_FunctionRef_fn_84929> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_be05a(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self { base: __Cr___optional_storage_base_FunctionRef_fn_38946::__Cr_new_in_place_t_Lambda_ref_52d44(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_Map_ref(p1: in_place_t, p2: Handle<Map>) -> Self {
        Self { base: __optional_storage_base_DirectHandle_Map::new_in_place_t_Handle_Map_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<MaybeDirectHandle<JSArray>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_JSArray_ref(p1: in_place_t, p2: Handle<JSArray>) -> Self {
        Self { base: __optional_storage_base_MaybeDirectHandle_JSArray::new_in_place_t_Handle_JSArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_DirectHandle_JSArray_ref(p1: in_place_t, p2: DirectHandle<JSArray>) -> Self {
        Self {
            base: __optional_storage_base_MaybeDirectHandle_JSArray::new_in_place_t_DirectHandle_JSArray_ref(p1, p2),
        }
    }
}

impl __Cr___optional_copy_base_def05<MaybeDirectHandle<String_>> {
    #[inline]
    pub unsafe fn new_in_place_t_MaybeHandle_String__ref(p1: in_place_t, p2: MaybeHandle<String_>) -> Self {
        Self { base: __optional_storage_base_MaybeDirectHandle_String_::new_in_place_t_MaybeHandle_String__ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<internal_PerThreadAssertScopeEmpty_a2f5d<false>> {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_storage_base_DisallowGarbageCollection::new_in_place_t(p1) }
    }
}

impl __optional_copy_base_1fd9 {
    #[inline]
    pub unsafe fn new_in_place_t_Tagged_GlobalDictionary_ref(
        p1: in_place_t,
        p2: internal_Tagged_c3d49<GlobalDictionary>,
    ) -> Self {
        Self { base: __optional_storage_base_20db::new_in_place_t_Tagged_GlobalDictionary_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<*mut VariableProxy> {
    #[inline]
    pub unsafe fn new_in_place_t_mutrtcvoid_ref(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: __optional_storage_base_VariableProxy_ptr::new_in_place_t_mutrtcvoid_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<Type> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Type_ref(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: __Cr___optional_storage_base_Type_34614::new_in_place_t_Float64Type_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<*mut ValueNode> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Constant_ptr_ref(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: __optional_storage_base_ValueNode_ptr::new_in_place_t_Float64Constant_ptr_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<ModuleWireBytes> {
    #[inline]
    pub unsafe fn new_in_place_t_span_const_u8_ref(p1: in_place_t, p2: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self { base: __optional_storage_base_ModuleWireBytes::new_in_place_t_span_const_u8_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<ValueType> {
    #[inline]
    pub unsafe fn new_in_place_t_IndependentHeapType_ref(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: __optional_storage_base_ValueType::new_in_place_t_IndependentHeapType_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_IndependentValueType_ref(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: __optional_storage_base_ValueType::new_in_place_t_IndependentValueType_ref(p1, p2) }
    }
}

impl __optional_copy_base_StackStartScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_62f47(this: *mut Self) {
        __optional_storage_base_StackStartScope::__Cr_dtor_f3a81(this as *mut __optional_storage_base_StackStartScope);
    }
}

impl __optional_copy_base_SweptPageState_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SweptPageState_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut SweepingState_SweptPageState,
    ) {
        __optional_storage_base_SweptPageState::ctor_in_place_t_SweptPageState_ref(
            this as *mut __optional_storage_base_SweptPageState,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43f3e(this: *mut Self) {
        __optional_storage_base_SweptPageState::__Cr_dtor_b2e36(this as *mut __optional_storage_base_SweptPageState);
    }
}

impl __optional_copy_base_CheckedAllocationSampler_0 {
    #[inline]
    pub unsafe fn new_in_place_t_HeapBase_ref_AllocationSampler_ref(
        p1: in_place_t,
        p2: *mut HeapBase,
        p3: *mut AllocationSampler,
    ) -> Self {
        Self {
            base: __optional_storage_base_CheckedAllocationSampler::new_in_place_t_HeapBase_ref_AllocationSampler_ref(
                p1, p2, p3,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9a1fa(this: *mut Self) {
        __optional_storage_base_CheckedAllocationSampler::__Cr_dtor_b5c99(
            this as *mut __optional_storage_base_CheckedAllocationSampler,
        );
    }
}

impl __optional_copy_base_InternalScope_0_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4614c(this: *mut Self) {
        __optional_storage_base_InternalScope_0_0::__Cr_dtor_a25a2(
            this as *mut __optional_storage_base_InternalScope_0_0,
        );
    }
}

impl __optional_copy_base_UnicodeString_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UnicodeString_ref(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_storage_base_UnicodeString::ctor_in_place_t_UnicodeString_ref(
            this as *mut __optional_storage_base_UnicodeString,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fc174(this: *mut Self) {
        __optional_storage_base_UnicodeString::__Cr_dtor_27f20(this as *mut __optional_storage_base_UnicodeString);
    }
}

impl __Cr___optional_copy_base_function_fn_0_50e22 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_a803c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr___optional_storage_base_function_fn_02044::__Cr_ctor_in_place_t_Lambda_ref_f067a(
            this as *mut __Cr___optional_storage_base_function_fn_02044,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5e56a(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_02044::__Cr_dtor_3280a(
            this as *mut __Cr___optional_storage_base_function_fn_02044,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_cf686(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_02044::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_02044, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_02044::__construct_from_8f9b(
            this as *mut __Cr___optional_storage_base_function_fn_02044,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_3e189 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_df378(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_ctor_in_place_t_Lambda_ref_3543e(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_2d748(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_ctor_in_place_t_Lambda_ref_c806c(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_1d258(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_ctor_in_place_t_Lambda_ref_15e08(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_67153(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_ctor_in_place_t_Lambda_ref_738c1(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_3b7ee(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_ctor_in_place_t_Lambda_ref_894ed(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4ee1b(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_aa79f::__Cr_dtor_df036(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_b45aa(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_aa79f::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_aa79f, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_aa79f::__construct_from_ad00(
            this as *mut __Cr___optional_storage_base_function_fn_aa79f,
            __opt,
        );
    }
}

impl __optional_copy_base_5e9f {
    #[inline]
    pub unsafe fn new_in_place_t_pair_JitPageReference_5d77_ref(
        p1: in_place_t,
        p2: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self {
            base: __optional_storage_base_567f::new_in_place_t_pair_JitPageReference_5d77_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4855c(this: *mut Self) {
        __optional_storage_base_567f::__Cr_dtor_5cbb1(this as *mut __optional_storage_base_567f);
    }
}

impl __optional_copy_base_shared_ptr_WasmWrapperHandle_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
        p1: in_place_t,
        p2: shared_ptr<WasmWrapperHandle>,
    ) -> Self {
        Self {
            base: __optional_storage_base_shared_ptr_WasmWrapperHandle::new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_69ad8(this: *mut Self) {
        __optional_storage_base_shared_ptr_WasmWrapperHandle::__Cr_dtor_2ba9f(
            this as *mut __optional_storage_base_shared_ptr_WasmWrapperHandle,
        );
    }
}

impl __optional_copy_base_unique_ptr_Duration_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_980ce(this: *mut Self) {
        __optional_storage_base_unique_ptr_Duration::__Cr_dtor_9e667(
            this as *mut __optional_storage_base_unique_ptr_Duration,
        );
    }
}

impl __optional_copy_base_unique_ptr_Instant_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7172a(this: *mut Self) {
        __optional_storage_base_unique_ptr_Instant::__Cr_dtor_4c334(
            this as *mut __optional_storage_base_unique_ptr_Instant,
        );
    }
}

impl __optional_copy_base_unique_ptr_ParsedDate_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_16bad(this: *mut Self) {
        __optional_storage_base_unique_ptr_ParsedDate::__Cr_dtor_1abb6(
            this as *mut __optional_storage_base_unique_ptr_ParsedDate,
        );
    }
}

impl __optional_copy_base_unique_ptr_ParsedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e7cb8(this: *mut Self) {
        __optional_storage_base_unique_ptr_ParsedDateTime::__Cr_dtor_67e70(
            this as *mut __optional_storage_base_unique_ptr_ParsedDateTime,
        );
    }
}

impl __optional_copy_base_unique_ptr_ParsedZonedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_f0df2(this: *mut Self) {
        __optional_storage_base_unique_ptr_ParsedZonedDateTime::__Cr_dtor_eb40b(
            this as *mut __optional_storage_base_unique_ptr_ParsedZonedDateTime,
        );
    }
}

impl __optional_copy_base_unique_ptr_PlainDate_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a46fb(this: *mut Self) {
        __optional_storage_base_unique_ptr_PlainDate::__Cr_dtor_b4877(
            this as *mut __optional_storage_base_unique_ptr_PlainDate,
        );
    }
}

impl __optional_copy_base_unique_ptr_PlainDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_54fdd(this: *mut Self) {
        __optional_storage_base_unique_ptr_PlainDateTime::__Cr_dtor_e4da8(
            this as *mut __optional_storage_base_unique_ptr_PlainDateTime,
        );
    }
}

impl __optional_copy_base_unique_ptr_PlainMonthDay_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2c1da(this: *mut Self) {
        __optional_storage_base_unique_ptr_PlainMonthDay::__Cr_dtor_d7a26(
            this as *mut __optional_storage_base_unique_ptr_PlainMonthDay,
        );
    }
}

impl __optional_copy_base_unique_ptr_PlainTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c380c(this: *mut Self) {
        __optional_storage_base_unique_ptr_PlainTime::__Cr_dtor_c8642(
            this as *mut __optional_storage_base_unique_ptr_PlainTime,
        );
    }
}

impl __optional_copy_base_unique_ptr_PlainYearMonth_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_81345(this: *mut Self) {
        __optional_storage_base_unique_ptr_PlainYearMonth::__Cr_dtor_8f621(
            this as *mut __optional_storage_base_unique_ptr_PlainYearMonth,
        );
    }
}

impl __optional_copy_base_unique_ptr_Provider_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_51b59(this: *mut Self) {
        __optional_storage_base_unique_ptr_Provider::__Cr_dtor_c5854(
            this as *mut __optional_storage_base_unique_ptr_Provider,
        );
    }
}

impl __optional_copy_base_unique_ptr_ZonedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e88a4(this: *mut Self) {
        __optional_storage_base_unique_ptr_ZonedDateTime::__Cr_dtor_41007(
            this as *mut __optional_storage_base_unique_ptr_ZonedDateTime,
        );
    }
}

impl __optional_copy_base_weak_ptr_NativeModule_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_NativeModule_ref(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_storage_base_weak_ptr_NativeModule::new_in_place_t_shared_ptr_NativeModule_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4728a(this: *mut Self) {
        __optional_storage_base_weak_ptr_NativeModule::__Cr_dtor_78fc8(
            this as *mut __optional_storage_base_weak_ptr_NativeModule,
        );
    }
}

impl __optional_copy_base_OwnedRelativeTo_0 {
    #[inline]
    pub unsafe fn new_in_place_t_OwnedRelativeTo_ref(p1: in_place_t, p2: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __optional_storage_base_OwnedRelativeTo::new_in_place_t_OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6c3f3(this: *mut Self) {
        __optional_storage_base_OwnedRelativeTo::__Cr_dtor_1e2af(this as *mut __optional_storage_base_OwnedRelativeTo);
    }
}

impl __optional_copy_base_MicrotasksScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_23d08(this: *mut Self) {
        __optional_storage_base_MicrotasksScope::__Cr_dtor_2ca4e(this as *mut __optional_storage_base_MicrotasksScope);
    }
}

impl __optional_copy_base_MutexGuard_0 {
    #[inline]
    pub unsafe fn new_in_place_t_MutexGuard_ref(p1: in_place_t, p2: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __optional_storage_base_MutexGuard::new_in_place_t_MutexGuard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_Mutex_ptr_ref(p1: in_place_t, p2: *mut Mutex) -> Self {
        Self {
            base: __optional_storage_base_MutexGuard::new_in_place_t_Mutex_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_91777(this: *mut Self) {
        __optional_storage_base_MutexGuard::__Cr_dtor_e97b0(this as *mut __optional_storage_base_MutexGuard);
    }
}

impl __optional_copy_base_RecursiveMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8950c(this: *mut Self) {
        __optional_storage_base_RecursiveMutexGuard::__Cr_dtor_9f459(
            this as *mut __optional_storage_base_RecursiveMutexGuard,
        );
    }
}

impl __optional_copy_base_SmallVector_ValueNode_ptr_8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_storage_base_SmallVector_ValueNode_ptr_8::ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
            this as *mut __optional_storage_base_SmallVector_ValueNode_ptr_8,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2d67e(this: *mut Self) {
        __optional_storage_base_SmallVector_ValueNode_ptr_8::__Cr_dtor_a0b7d(
            this as *mut __optional_storage_base_SmallVector_ValueNode_ptr_8,
        );
    }
}

impl __optional_copy_base_SideEffectCheckScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b980f(this: *mut Self) {
        __optional_storage_base_SideEffectCheckScope::__Cr_dtor_e9f0a(
            this as *mut __optional_storage_base_SideEffectCheckScope,
        );
    }
}

impl __optional_copy_base_b832 {
    #[inline]
    pub unsafe fn __Cr_dtor_d9989(this: *mut Self) {
        __optional_storage_base_258e::__Cr_dtor_367f6(this as *mut __optional_storage_base_258e);
    }
}

impl __optional_copy_base_6f17 {
    #[inline]
    pub unsafe fn __Cr_dtor_f1852(this: *mut Self) {
        __optional_storage_base_ae9d::__Cr_dtor_37314(this as *mut __optional_storage_base_ae9d);
    }
}

impl __optional_copy_base_AllocationCounter_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a2894(this: *mut Self) {
        __optional_storage_base_AllocationCounter::__Cr_dtor_d0b01(
            this as *mut __optional_storage_base_AllocationCounter,
        );
    }
}

impl __optional_copy_base_AllowReindexScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_32290(this: *mut Self) {
        __optional_storage_base_AllowReindexScope::__Cr_dtor_fcc89(
            this as *mut __optional_storage_base_AllowReindexScope,
        );
    }
}

impl __optional_copy_base_HeritageParsingScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ef4a8(this: *mut Self) {
        __optional_storage_base_HeritageParsingScope::__Cr_dtor_d7460(
            this as *mut __optional_storage_base_HeritageParsingScope,
        );
    }
}

impl __optional_copy_base_CompactionSpace_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2e5bd(this: *mut Self) {
        __optional_storage_base_CompactionSpace::__Cr_dtor_da521(this as *mut __optional_storage_base_CompactionSpace);
    }
}

impl __optional_copy_base_DisableTemporaryObjectTracking_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b7135(this: *mut Self) {
        __optional_storage_base_DisableTemporaryObjectTracking::__Cr_dtor_d0eda(
            this as *mut __optional_storage_base_DisableTemporaryObjectTracking,
        );
    }
}

impl __optional_copy_base_DisallowJavascriptExecution_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_f6cf5(this: *mut Self) {
        __optional_storage_base_DisallowJavascriptExecution::__Cr_dtor_47dba(
            this as *mut __optional_storage_base_DisallowJavascriptExecution,
        );
    }
}

impl __optional_copy_base_2ab9 {
    #[inline]
    pub unsafe fn __Cr_dtor_0519a(this: *mut Self) {
        __optional_storage_base_4047::__Cr_dtor_9b9fe(this as *mut __optional_storage_base_4047);
    }
}

impl __optional_copy_base_EmbedderStackStateScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b88c5(this: *mut Self) {
        __optional_storage_base_EmbedderStackStateScope::__Cr_dtor_03e9b(
            this as *mut __optional_storage_base_EmbedderStackStateScope,
        );
    }
}

impl __optional_copy_base_FastJsonStringifier_u16_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_54f80(this: *mut Self) {
        __optional_storage_base_FastJsonStringifier_u16::__Cr_dtor_0df4c(
            this as *mut __optional_storage_base_FastJsonStringifier_u16,
        );
    }
}

impl __optional_copy_base_GlobalSafepointScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d60c(this: *mut Self) {
        __optional_storage_base_GlobalSafepointScope::__Cr_dtor_4c90e(
            this as *mut __optional_storage_base_GlobalSafepointScope,
        );
    }
}

impl __optional_copy_base_IgnoreLocalGCRequests_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1f556(this: *mut Self) {
        __optional_storage_base_IgnoreLocalGCRequests::__Cr_dtor_55b5c(
            this as *mut __optional_storage_base_IgnoreLocalGCRequests,
        );
    }
}

impl __optional_copy_base_ExceptionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ac95e(this: *mut Self) {
        __optional_storage_base_ExceptionScope::__Cr_dtor_8bd54(this as *mut __optional_storage_base_ExceptionScope);
    }
}

impl __optional_copy_base_IsolateSafepointScope_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_IsolateSafepointScope_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut IsolateSafepointScope,
    ) {
        __optional_storage_base_IsolateSafepointScope::ctor_in_place_t_IsolateSafepointScope_ref(
            this as *mut __optional_storage_base_IsolateSafepointScope,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_072e8(this: *mut Self) {
        __optional_storage_base_IsolateSafepointScope::__Cr_dtor_28a69(
            this as *mut __optional_storage_base_IsolateSafepointScope,
        );
    }
}

impl __optional_copy_base_LinearAreaOriginalData_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cbab6(this: *mut Self) {
        __optional_storage_base_LinearAreaOriginalData::__Cr_dtor_d83ae(
            this as *mut __optional_storage_base_LinearAreaOriginalData,
        );
    }
}

impl __optional_copy_base_MainAllocator_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fc617(this: *mut Self) {
        __optional_storage_base_MainAllocator::__Cr_dtor_7ec36(this as *mut __optional_storage_base_MainAllocator);
    }
}

impl __optional_copy_base_Local_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fca17(this: *mut Self) {
        __optional_storage_base_Local::__Cr_dtor_b1278(this as *mut __optional_storage_base_Local);
    }
}

impl __optional_copy_base_MemoryChunkAllocationResult_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryChunkAllocationResult_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __optional_storage_base_MemoryChunkAllocationResult::ctor_in_place_t_MemoryChunkAllocationResult_ref(
            this as *mut __optional_storage_base_MemoryChunkAllocationResult,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d9d9f(this: *mut Self) {
        __optional_storage_base_MemoryChunkAllocationResult::__Cr_dtor_8cedb(
            this as *mut __optional_storage_base_MemoryChunkAllocationResult,
        );
    }
}

impl __optional_copy_base_PooledVirtualMemory_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledVirtualMemory_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __optional_storage_base_PooledVirtualMemory::ctor_in_place_t_PooledVirtualMemory_ref(
            this as *mut __optional_storage_base_PooledVirtualMemory,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5c8ef(this: *mut Self) {
        __optional_storage_base_PooledVirtualMemory::__Cr_dtor_77cb0(
            this as *mut __optional_storage_base_PooledVirtualMemory,
        );
    }
}

impl __optional_copy_base_OFStream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_9e93f(this: *mut Self) {
        __optional_storage_base_OFStream::__Cr_dtor_a643d(this as *mut __optional_storage_base_OFStream);
    }
}

impl __optional_copy_base_OptionalTimedHistogramScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_d9959(this: *mut Self) {
        __optional_storage_base_OptionalTimedHistogramScope::__Cr_dtor_08318(
            this as *mut __optional_storage_base_OptionalTimedHistogramScope,
        );
    }
}

impl __optional_copy_base_ParkedMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_59854(this: *mut Self) {
        __optional_storage_base_ParkedMutexGuard::__Cr_dtor_76698(
            this as *mut __optional_storage_base_ParkedMutexGuard,
        );
    }
}

impl __optional_copy_base_PooledPage_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledPage_ref(this: *mut Self, p1: in_place_t, p2: *mut PooledPage) {
        __optional_storage_base_PooledPage::ctor_in_place_t_PooledPage_ref(
            this as *mut __optional_storage_base_PooledPage,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_755c5(this: *mut Self) {
        __optional_storage_base_PooledPage::__Cr_dtor_1ef48(this as *mut __optional_storage_base_PooledPage);
    }
}

impl __optional_copy_base_RwxMemoryWriteScope_0 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __optional_storage_base_RwxMemoryWriteScope::__Cr_new_in_place_t_i8_array_ref_224af(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_39eb1(this: *mut Self) {
        __optional_storage_base_RwxMemoryWriteScope::__Cr_dtor_8b464(
            this as *mut __optional_storage_base_RwxMemoryWriteScope,
        );
    }
}

impl __optional_copy_base_SafepointScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_5c2cc(this: *mut Self) {
        __optional_storage_base_SafepointScope::__Cr_dtor_9de38(this as *mut __optional_storage_base_SafepointScope);
    }
}

impl __optional_copy_base_SetCurrentIsolateScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_48009(this: *mut Self) {
        __optional_storage_base_SetCurrentIsolateScope::__Cr_dtor_1acba(
            this as *mut __optional_storage_base_SetCurrentIsolateScope,
        );
    }
}

impl __optional_copy_base_dfde {
    #[inline]
    pub unsafe fn __Cr_dtor_06855(this: *mut Self) {
        __optional_storage_base_099c::__Cr_dtor_d1832(this as *mut __optional_storage_base_099c);
    }
}

impl __optional_copy_base_StdoutStream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e938f(this: *mut Self) {
        __optional_storage_base_StdoutStream::__Cr_dtor_31044(this as *mut __optional_storage_base_StdoutStream);
    }
}

impl __optional_copy_base_FlatContent_0 {
    #[inline]
    pub unsafe fn new_in_place_t_FlatContent_ref(p1: in_place_t, p2: *mut String__FlatContent) -> Self {
        Self {
            base: __optional_storage_base_FlatContent::new_in_place_t_FlatContent_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_copy_base_SuppressDebug_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_efa7d(this: *mut Self) {
        __optional_storage_base_SuppressDebug::__Cr_dtor_a1c4a(this as *mut __optional_storage_base_SuppressDebug);
    }
}

impl __optional_copy_base_JitPageReference_0 {
    #[inline]
    pub unsafe fn new_in_place_t_JitPageReference_ref(
        p1: in_place_t,
        p2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self {
            base: __optional_storage_base_JitPageReference::new_in_place_t_JitPageReference_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4e2b4(this: *mut Self) {
        __optional_storage_base_JitPageReference::__Cr_dtor_2dbcc(
            this as *mut __optional_storage_base_JitPageReference,
        );
    }
}

impl __optional_copy_base_TimedHistogramScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_26498(this: *mut Self) {
        __optional_storage_base_TimedHistogramScope::__Cr_dtor_e406b(
            this as *mut __optional_storage_base_TimedHistogramScope,
        );
    }
}

impl __optional_copy_base_UnparkedScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b288d(this: *mut Self) {
        __optional_storage_base_UnparkedScope::__Cr_dtor_dc9f2(this as *mut __optional_storage_base_UnparkedScope);
    }
}

impl __optional_copy_base_VirtualMemory_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_VirtualMemory_ref(this: *mut Self, p1: in_place_t, p2: *mut VirtualMemory) {
        __optional_storage_base_VirtualMemory::ctor_in_place_t_VirtualMemory_ref(
            this as *mut __optional_storage_base_VirtualMemory,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a21bb(this: *mut Self) {
        __optional_storage_base_VirtualMemory::__Cr_dtor_e661d(this as *mut __optional_storage_base_VirtualMemory);
    }
}

impl __optional_copy_base_Zone_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c8f5d(this: *mut Self) {
        __optional_storage_base_Zone::__Cr_dtor_8ce36(this as *mut __optional_storage_base_Zone);
    }
}

impl __optional_copy_base_ZoneMap_i32_i32_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4e3c8(this: *mut Self) {
        __optional_storage_base_ZoneMap_i32_i32::__Cr_dtor_8331a(this as *mut __optional_storage_base_ZoneMap_i32_i32);
    }
}

impl __optional_copy_base_BytecodeOffsetIterator_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b9f75(this: *mut Self) {
        __optional_storage_base_BytecodeOffsetIterator::__Cr_dtor_bfe3b(
            this as *mut __optional_storage_base_BytecodeOffsetIterator,
        );
    }
}

impl __optional_copy_base_TFDataAndPipeline_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_293a3(this: *mut Self) {
        __optional_storage_base_TFDataAndPipeline::__Cr_dtor_7ac2f(
            this as *mut __optional_storage_base_TFDataAndPipeline,
        );
    }
}

impl __optional_copy_base_ElementAccessInfo_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_ElementAccessInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut ElementAccessInfo) {
        __optional_storage_base_ElementAccessInfo::ctor_in_place_t_ElementAccessInfo_ref(
            this as *mut __optional_storage_base_ElementAccessInfo,
            p1,
            p2,
        );
    }
}

impl __optional_copy_base_PipelineState_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_storage_base_PipelineState::ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
            this as *mut __optional_storage_base_PipelineState,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5762c(this: *mut Self) {
        __optional_storage_base_PipelineState::__Cr_dtor_acb37(this as *mut __optional_storage_base_PipelineState);
    }
}

impl __optional_copy_base_83a6 {
    #[inline]
    pub unsafe fn __Cr_dtor_5da09(this: *mut Self) {
        __optional_storage_base_2587::__Cr_dtor_4eca7(this as *mut __optional_storage_base_2587);
    }
}

impl __optional_copy_base_11af {
    #[inline]
    pub unsafe fn __Cr_dtor_9cea6(this: *mut Self) {
        __optional_storage_base_493c::__Cr_dtor_94406(this as *mut __optional_storage_base_493c);
    }
}

impl __optional_copy_base_114e {
    #[inline]
    pub unsafe fn __Cr_dtor_c738d(this: *mut Self) {
        __optional_storage_base_aa5e::__Cr_dtor_d334a(this as *mut __optional_storage_base_aa5e);
    }
}

impl __optional_copy_base_7bcc {
    #[inline]
    pub unsafe fn __Cr_dtor_9f7bb(this: *mut Self) {
        __optional_storage_base_56c2::__Cr_dtor_53ec0(this as *mut __optional_storage_base_56c2);
    }
}

impl __optional_copy_base_ce1d {
    #[inline]
    pub unsafe fn __Cr_dtor_cd7c3(this: *mut Self) {
        __optional_storage_base_180a::__Cr_dtor_b8da3(this as *mut __optional_storage_base_180a);
    }
}

impl __optional_copy_base_471e {
    #[inline]
    pub unsafe fn __Cr_dtor_6fa6a(this: *mut Self) {
        __optional_storage_base_e8b9::__Cr_dtor_dc84c(this as *mut __optional_storage_base_e8b9);
    }
}

impl __optional_copy_base_dcf0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4803c(this: *mut Self) {
        __optional_storage_base_ede1::__Cr_dtor_b4a14(this as *mut __optional_storage_base_ede1);
    }
}

impl __optional_copy_base_e754 {
    #[inline]
    pub unsafe fn __Cr_dtor_7d95c(this: *mut Self) {
        __optional_storage_base_14f6::__Cr_dtor_d8249(this as *mut __optional_storage_base_14f6);
    }
}

impl __optional_copy_base_e4df {
    #[inline]
    pub unsafe fn __Cr_dtor_4c278(this: *mut Self) {
        __optional_storage_base_19db::__Cr_dtor_1cd6a(this as *mut __optional_storage_base_19db);
    }
}

impl __optional_copy_base_ade0 {
    #[inline]
    pub unsafe fn __Cr_dtor_947ad(this: *mut Self) {
        __optional_storage_base_1ff5::__Cr_dtor_b0662(this as *mut __optional_storage_base_1ff5);
    }
}

impl __optional_copy_base_9026 {
    #[inline]
    pub unsafe fn __Cr_dtor_b9244(this: *mut Self) {
        __optional_storage_base_5e5b::__Cr_dtor_93dc6(this as *mut __optional_storage_base_5e5b);
    }
}

impl __optional_copy_base_7ca4 {
    #[inline]
    pub unsafe fn __Cr_dtor_20be1(this: *mut Self) {
        __optional_storage_base_04ff::__Cr_dtor_1296e(this as *mut __optional_storage_base_04ff);
    }
}

impl __optional_copy_base_facc {
    #[inline]
    pub unsafe fn __Cr_dtor_70f89(this: *mut Self) {
        __optional_storage_base_c663::__Cr_dtor_1f9ed(this as *mut __optional_storage_base_c663);
    }
}

impl __optional_copy_base_c03c {
    #[inline]
    pub unsafe fn __Cr_dtor_fc5a1(this: *mut Self) {
        __optional_storage_base_b01d::__Cr_dtor_ebbf9(this as *mut __optional_storage_base_b01d);
    }
}

impl __optional_copy_base_e567 {
    #[inline]
    pub unsafe fn __Cr_dtor_74d09(this: *mut Self) {
        __optional_storage_base_199b::__Cr_dtor_1313c(this as *mut __optional_storage_base_199b);
    }
}

impl __optional_copy_base_c079 {
    #[inline]
    pub unsafe fn __Cr_dtor_28f0d(this: *mut Self) {
        __optional_storage_base_342b::__Cr_dtor_54408(this as *mut __optional_storage_base_342b);
    }
}

impl __optional_copy_base_a415 {
    #[inline]
    pub unsafe fn __Cr_dtor_c3a44(this: *mut Self) {
        __optional_storage_base_b777::__Cr_dtor_117f6(this as *mut __optional_storage_base_b777);
    }
}

impl __optional_copy_base_ea46 {
    #[inline]
    pub unsafe fn __Cr_dtor_69df8(this: *mut Self) {
        __optional_storage_base_14db::__Cr_dtor_f786a(this as *mut __optional_storage_base_14db);
    }
}

impl __optional_copy_base_09bc {
    #[inline]
    pub unsafe fn __Cr_dtor_0a6cc(this: *mut Self) {
        __optional_storage_base_b4dd::__Cr_dtor_a3c87(this as *mut __optional_storage_base_b4dd);
    }
}

impl __optional_copy_base_8ac0 {
    #[inline]
    pub unsafe fn __Cr_dtor_43685(this: *mut Self) {
        __optional_storage_base_8566::__Cr_dtor_1ecdf(this as *mut __optional_storage_base_8566);
    }
}

impl __optional_copy_base_c910 {
    #[inline]
    pub unsafe fn __Cr_dtor_95be0(this: *mut Self) {
        __optional_storage_base_291d::__Cr_dtor_97fbe(this as *mut __optional_storage_base_291d);
    }
}

impl __optional_copy_base_0279 {
    #[inline]
    pub unsafe fn __Cr_dtor_d64c0(this: *mut Self) {
        __optional_storage_base_34d3::__Cr_dtor_92b87(this as *mut __optional_storage_base_34d3);
    }
}

impl __optional_copy_base_55e2 {
    #[inline]
    pub unsafe fn __Cr_dtor_dcae3(this: *mut Self) {
        __optional_storage_base_98fc::__Cr_dtor_93fbf(this as *mut __optional_storage_base_98fc);
    }
}

impl __optional_copy_base_3805 {
    #[inline]
    pub unsafe fn __Cr_dtor_6f217(this: *mut Self) {
        __optional_storage_base_522f::__Cr_dtor_19d27(this as *mut __optional_storage_base_522f);
    }
}

impl __optional_copy_base_a89c {
    #[inline]
    pub unsafe fn __Cr_dtor_54225(this: *mut Self) {
        __optional_storage_base_c5ad::__Cr_dtor_3ba3b(this as *mut __optional_storage_base_c5ad);
    }
}

impl __optional_copy_base_9778 {
    #[inline]
    pub unsafe fn __Cr_dtor_58c30(this: *mut Self) {
        __optional_storage_base_287a::__Cr_dtor_18b59(this as *mut __optional_storage_base_287a);
    }
}

impl __optional_copy_base_ecdd {
    #[inline]
    pub unsafe fn __Cr_dtor_9e56e(this: *mut Self) {
        __optional_storage_base_1648::__Cr_dtor_270fb(this as *mut __optional_storage_base_1648);
    }
}

impl __optional_copy_base_MemoryAnalyzer_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_9caf0(this: *mut Self) {
        __optional_storage_base_MemoryAnalyzer::__Cr_dtor_fbfbd(this as *mut __optional_storage_base_MemoryAnalyzer);
    }
}

impl __optional_copy_base_PipelineData_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a3c27(this: *mut Self) {
        __optional_storage_base_PipelineData::__Cr_dtor_ae8e9(this as *mut __optional_storage_base_PipelineData);
    }
}

impl __optional_copy_base_CodegenComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_03dc6(this: *mut Self) {
        __optional_storage_base_CodegenComponent::__Cr_dtor_ccf8b(
            this as *mut __optional_storage_base_CodegenComponent,
        );
    }
}

impl __optional_copy_base_GraphComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_14e7b(this: *mut Self) {
        __optional_storage_base_GraphComponent::__Cr_dtor_b66b1(this as *mut __optional_storage_base_GraphComponent);
    }
}

impl __optional_copy_base_InstructionComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_520a5(this: *mut Self) {
        __optional_storage_base_InstructionComponent::__Cr_dtor_9ce44(
            this as *mut __optional_storage_base_InstructionComponent,
        );
    }
}

impl __optional_copy_base_RegisterComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cebb5(this: *mut Self) {
        __optional_storage_base_RegisterComponent::__Cr_dtor_11936(
            this as *mut __optional_storage_base_RegisterComponent,
        );
    }
}

impl __optional_copy_base_ContextScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8f592(this: *mut Self) {
        __optional_storage_base_ContextScope::__Cr_dtor_52d92(this as *mut __optional_storage_base_ContextScope);
    }
}

impl __optional_copy_base_CurrentScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_aaf8c(this: *mut Self) {
        __optional_storage_base_CurrentScope::__Cr_dtor_5da26(this as *mut __optional_storage_base_CurrentScope);
    }
}

impl __optional_copy_base_HoleCheckElisionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2bc22(this: *mut Self) {
        __optional_storage_base_HoleCheckElisionScope::__Cr_dtor_47c16(
            this as *mut __optional_storage_base_HoleCheckElisionScope,
        );
    }
}

impl __optional_copy_base_BasicBlockRef_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, p2: *mut BasicBlockRef) {
        __optional_storage_base_BasicBlockRef::ctor_in_place_t_BasicBlockRef_ptr_ref(
            this as *mut __optional_storage_base_BasicBlockRef,
            p1,
            p2,
        );
    }
}

impl __optional_copy_base_MaglevGraphLabellerScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_85b73(this: *mut Self) {
        __optional_storage_base_MaglevGraphLabellerScope::__Cr_dtor_341e8(
            this as *mut __optional_storage_base_MaglevGraphLabellerScope,
        );
    }
}

impl __optional_copy_base_LoopInfo_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_LoopInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut MaglevLoopPeeler_LoopInfo) {
        __optional_storage_base_LoopInfo::ctor_in_place_t_LoopInfo_ref(
            this as *mut __optional_storage_base_LoopInfo,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7143(this: *mut Self) {
        __optional_storage_base_LoopInfo::__Cr_dtor_96be0(this as *mut __optional_storage_base_LoopInfo);
    }
}

impl __optional_copy_base_Label_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_facf7(this: *mut Self) {
        __optional_storage_base_Label::__Cr_dtor_cccc5(this as *mut __optional_storage_base_Label);
    }
}

impl __optional_copy_base_CompileLazyTimingScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c5477(this: *mut Self) {
        __optional_storage_base_CompileLazyTimingScope::__Cr_dtor_b760a(
            this as *mut __optional_storage_base_CompileLazyTimingScope,
        );
    }
}

impl __optional_copy_base_TraceFunctionExit_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_80b63(this: *mut Self) {
        __optional_storage_base_TraceFunctionExit::__Cr_dtor_bfc82(
            this as *mut __optional_storage_base_TraceFunctionExit,
        );
    }
}

impl __optional_copy_base_CompilationEnv_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_bf0ef(this: *mut Self) {
        __optional_storage_base_CompilationEnv::__Cr_dtor_42329(this as *mut __optional_storage_base_CompilationEnv);
    }
}

impl __optional_copy_base_GeneratorRecursionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_50559(this: *mut Self) {
        __optional_storage_base_GeneratorRecursionScope::__Cr_dtor_e9f7e(
            this as *mut __optional_storage_base_GeneratorRecursionScope,
        );
    }
}

impl __optional_copy_base_String16_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_ff0dc(this: *mut Self, p1: in_place_t, p2: *const String16) {
        __optional_storage_base_String16::__Cr_ctor_in_place_t_String16_ref_6cfe3(
            this as *mut __optional_storage_base_String16,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_49ec3(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_storage_base_String16::__Cr_ctor_in_place_t_String16_ref_b783c(
            this as *mut __optional_storage_base_String16,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_3d48e(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_storage_base_String16::__Cr_ctor_in_place_t_String16_ref_733d7(
            this as *mut __optional_storage_base_String16,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0450e(this: *mut Self) {
        __optional_storage_base_String16::__Cr_dtor_0d7d1(this as *mut __optional_storage_base_String16);
    }
}

impl __optional_copy_base_Binary_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8e596(this: *mut Self) {
        __optional_storage_base_Binary::__Cr_dtor_7e0f8(this as *mut __optional_storage_base_Binary);
    }
}

impl __optional_move_base_bool_1 {
    #[inline]
    pub unsafe fn new_in_place_t_bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<bool>::new_in_place_t_bool_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_c196b(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<bool>::__Cr_new_in_place_t_i32_ref_9a4d9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_323c6() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<bool>::__Cr_new_f35c9(), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base_6103 {
    #[inline]
    pub unsafe fn new_in_place_t_FieldConstnessDependency_ptr_ref(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*const CompilationDependency>::new_in_place_t_FieldConstnessDependency_ptr_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base_const_Operator_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_8f3f5(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_84cc3(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedNoWri(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedNoWri(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedNo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_5930b(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_4c1c7(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedNo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedSi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedSi(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkWord32No(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkWord32No(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedPoint(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedPoint(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedPointerNo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedPointerNo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedPo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedPointerNo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedPo(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_f64_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_47b19(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<f64>::__Cr_new_in_place_t_i32_ref_217d1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_e594d() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<f64>::__Cr_new_a0dd2(), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base_f32_1 {
    #[inline]
    pub unsafe fn __Cr_new_c8676() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<f32>::__Cr_new_5e2f2(), _of: std::marker::PhantomData }
    }
}

impl __Cr___optional_move_base_Type_1_0381d {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_7f995(p1: in_place_t, p2: u32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<i32>::__Cr_new_in_place_t_u32_ref_ebde1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_isize_1 {
    #[inline]
    pub unsafe fn __Cr_new_1a530() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<isize>::__Cr_new_ff8c1(), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base_optional_usize_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_877b1(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<__Cr_optional_15d95<usize>>::__Cr_new_in_place_t_usize_ref_44779(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_Disambiguation_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_19997(p1: in_place_t, p2: Disambiguation_Value) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<temporal_rs_Disambiguation>::__Cr_new_in_place_t_Value_ref_38302(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_DisplayCalendar_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_eff99(p1: in_place_t, p2: DisplayCalendar_Value) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<temporal_rs_DisplayCalendar>::__Cr_new_in_place_t_Value_ref_82b45(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_DisplayOffset_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_4d271(p1: in_place_t, p2: DisplayOffset_Value) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<temporal_rs_DisplayOffset>::__Cr_new_in_place_t_Value_ref_bd920(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_DisplayTimeZone_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_ee7b3(p1: in_place_t, p2: DisplayTimeZone_Value) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<temporal_rs_DisplayTimeZone>::__Cr_new_in_place_t_Value_ref_69eef(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_OffsetDisambiguation_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_bcdfc(p1: in_place_t, p2: OffsetDisambiguation_Value) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<temporal_rs_OffsetDisambiguation>::__Cr_new_in_place_t_Value_ref_3fbf5(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_Unit_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_960dd(p1: in_place_t, p2: Unit_Value) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<temporal_rs_Unit>::__Cr_new_in_place_t_Value_ref_a1d95(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_Value_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_d8d9f(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<u32>::__Cr_new_in_place_t_i32_ref_71cd9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_3ef6f(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<u32>::__Cr_new_in_place_t_usize_ref_b396d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_ElementOfImplCorpusType_1 {
    #[inline]
    pub unsafe fn new_in_place_t_f64_ref(p1: in_place_t, p2: f64) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<usize>::new_in_place_t_f64_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_isize_ref(p1: in_place_t, p2: isize) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<usize>::new_in_place_t_isize_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_57125(p1: in_place_t, p2: u32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<usize>::__Cr_new_in_place_t_u32_ref_78feb(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_base_FunctionRef_fn_1_ff5f8 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_9f02a(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<base_FunctionRef_fn_4e4b8>::__Cr_new_in_place_t_Lambda_ref_bf974(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_base_FunctionRef_fn_1_d0d90 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_b27c7(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<base_FunctionRef_fn_84929>::__Cr_new_in_place_t_Lambda_ref_be05a(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_DirectHandle_Map_1 {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_Map_ref(p1: in_place_t, p2: Handle<Map>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<DirectHandle<Map>>::new_in_place_t_Handle_Map_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __Cr___optional_move_base_2a4f5<InstructionStream_WriteBarrierPromise, __optional_copy_base_WriteBarrierPromise_0>
{
    #[inline]
    pub unsafe fn __Cr_new_5b97f() -> Self {
        Self { base: __optional_copy_base_WriteBarrierPromise_0::__Cr_new_80daf(), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base_MaybeDirectHandle_JSArray_1 {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_JSArray_ref(p1: in_place_t, p2: Handle<JSArray>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<MaybeDirectHandle<JSArray>>::new_in_place_t_Handle_JSArray_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_DirectHandle_JSArray_ref(p1: in_place_t, p2: DirectHandle<JSArray>) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<MaybeDirectHandle<JSArray>>::new_in_place_t_DirectHandle_JSArray_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_MaybeDirectHandle_String__1 {
    #[inline]
    pub unsafe fn new_in_place_t_MaybeHandle_String__ref(p1: in_place_t, p2: MaybeHandle<String_>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<MaybeDirectHandle<String_>>::new_in_place_t_MaybeHandle_String__ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_DisallowGarbageCollection_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::new_in_place_t(
                p1,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_7688 {
    #[inline]
    pub unsafe fn new_in_place_t_Tagged_GlobalDictionary_ref(
        p1: in_place_t,
        p2: internal_Tagged_c3d49<GlobalDictionary>,
    ) -> Self {
        Self {
            base: __optional_copy_base_1fd9::new_in_place_t_Tagged_GlobalDictionary_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_VariableProxy_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t_mutrtcvoid_ref(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<*mut VariableProxy>::new_in_place_t_mutrtcvoid_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_base_Type_1_cb762 {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Type_ref(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<Type>::new_in_place_t_Float64Type_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Constant_ptr_ref(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<*mut ValueNode>::new_in_place_t_Float64Constant_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_ModuleWireBytes_1 {
    #[inline]
    pub unsafe fn new_in_place_t_span_const_u8_ref(p1: in_place_t, p2: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<ModuleWireBytes>::new_in_place_t_span_const_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_ValueType_1 {
    #[inline]
    pub unsafe fn new_in_place_t_IndependentHeapType_ref(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<ValueType>::new_in_place_t_IndependentHeapType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_IndependentValueType_ref(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<ValueType>::new_in_place_t_IndependentValueType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_StackStartScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a104a(this: *mut Self) {
        __optional_copy_base_StackStartScope_0::__Cr_dtor_62f47(this as *mut __optional_copy_base_StackStartScope_0);
    }
}

impl __optional_move_base_SweptPageState_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SweptPageState_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut SweepingState_SweptPageState,
    ) {
        __optional_copy_base_SweptPageState_0::ctor_in_place_t_SweptPageState_ref(
            this as *mut __optional_copy_base_SweptPageState_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6ed76(this: *mut Self) {
        __optional_copy_base_SweptPageState_0::__Cr_dtor_43f3e(this as *mut __optional_copy_base_SweptPageState_0);
    }
}

impl __optional_move_base_CheckedAllocationSampler_0 {
    #[inline]
    pub unsafe fn new_in_place_t_HeapBase_ref_AllocationSampler_ref(
        p1: in_place_t,
        p2: *mut HeapBase,
        p3: *mut AllocationSampler,
    ) -> Self {
        Self {
            base: __optional_copy_base_CheckedAllocationSampler_0::new_in_place_t_HeapBase_ref_AllocationSampler_ref(
                p1, p2, p3,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48992(this: *mut Self) {
        __optional_copy_base_CheckedAllocationSampler_0::__Cr_dtor_9a1fa(
            this as *mut __optional_copy_base_CheckedAllocationSampler_0,
        );
    }
}

impl __optional_move_base_InternalScope_0_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_f7b8a(this: *mut Self) {
        __optional_copy_base_InternalScope_0_0_0::__Cr_dtor_4614c(
            this as *mut __optional_copy_base_InternalScope_0_0_0,
        );
    }
}

impl __optional_move_base_UnicodeString_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UnicodeString_ref(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_copy_base_UnicodeString_0::ctor_in_place_t_UnicodeString_ref(
            this as *mut __optional_copy_base_UnicodeString_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_adf1c(this: *mut Self) {
        __optional_copy_base_UnicodeString_0::__Cr_dtor_fc174(this as *mut __optional_copy_base_UnicodeString_0);
    }
}

impl __Cr___optional_move_base_function_fn_0_1039c {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_182ad(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr___optional_copy_base_function_fn_0_50e22::__Cr_ctor_in_place_t_Lambda_ref_a803c(
            this as *mut __Cr___optional_copy_base_function_fn_0_50e22,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_59ef9(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_50e22::__Cr_dtor_5e56a(
            this as *mut __Cr___optional_copy_base_function_fn_0_50e22,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_515fc(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_50e22::__Cr_ctor___optional_copy_base_function_fn_0_ref_cf686(
            this as *mut __Cr___optional_copy_base_function_fn_0_50e22,
            p1 as *const __Cr___optional_copy_base_function_fn_0_50e22,
        );
    }
}

impl __Cr___optional_move_base_function_fn_0_8ffec {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_a59e5(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor_in_place_t_Lambda_ref_df378(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_1ab42(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor_in_place_t_Lambda_ref_2d748(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_049cb(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor_in_place_t_Lambda_ref_1d258(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_068c0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor_in_place_t_Lambda_ref_67153(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_03d14(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor_in_place_t_Lambda_ref_3b7ee(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_62c44(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_dtor_4ee1b(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_6c830(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_3e189::__Cr_ctor___optional_copy_base_function_fn_0_ref_b45aa(
            this as *mut __Cr___optional_copy_base_function_fn_0_3e189,
            p1 as *const __Cr___optional_copy_base_function_fn_0_3e189,
        );
    }
}

impl __optional_move_base_f124 {
    #[inline]
    pub unsafe fn new_in_place_t_pair_JitPageReference_5d77_ref(
        p1: in_place_t,
        p2: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self {
            base: __optional_copy_base_5e9f::new_in_place_t_pair_JitPageReference_5d77_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2dbf7(this: *mut Self) {
        __optional_copy_base_5e9f::__Cr_dtor_4855c(this as *mut __optional_copy_base_5e9f);
    }
}

impl __optional_move_base_shared_ptr_WasmWrapperHandle_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
        p1: in_place_t,
        p2: shared_ptr<WasmWrapperHandle>,
    ) -> Self {
        Self {
            base: __optional_copy_base_shared_ptr_WasmWrapperHandle_0::new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ccfab(this: *mut Self) {
        __optional_copy_base_shared_ptr_WasmWrapperHandle_0::__Cr_dtor_69ad8(
            this as *mut __optional_copy_base_shared_ptr_WasmWrapperHandle_0,
        );
    }
}

impl __optional_move_base_unique_ptr_Duration_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_0637e(this: *mut Self) {
        __optional_copy_base_unique_ptr_Duration_0::__Cr_dtor_980ce(
            this as *mut __optional_copy_base_unique_ptr_Duration_0,
        );
    }
}

impl __optional_move_base_unique_ptr_Instant_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_eb048(this: *mut Self) {
        __optional_copy_base_unique_ptr_Instant_0::__Cr_dtor_7172a(
            this as *mut __optional_copy_base_unique_ptr_Instant_0,
        );
    }
}

impl __optional_move_base_unique_ptr_ParsedDate_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_9d603(this: *mut Self) {
        __optional_copy_base_unique_ptr_ParsedDate_0::__Cr_dtor_16bad(
            this as *mut __optional_copy_base_unique_ptr_ParsedDate_0,
        );
    }
}

impl __optional_move_base_unique_ptr_ParsedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c6a46(this: *mut Self) {
        __optional_copy_base_unique_ptr_ParsedDateTime_0::__Cr_dtor_e7cb8(
            this as *mut __optional_copy_base_unique_ptr_ParsedDateTime_0,
        );
    }
}

impl __optional_move_base_unique_ptr_ParsedZonedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4b6bb(this: *mut Self) {
        __optional_copy_base_unique_ptr_ParsedZonedDateTime_0::__Cr_dtor_f0df2(
            this as *mut __optional_copy_base_unique_ptr_ParsedZonedDateTime_0,
        );
    }
}

impl __optional_move_base_unique_ptr_PlainDate_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_34902(this: *mut Self) {
        __optional_copy_base_unique_ptr_PlainDate_0::__Cr_dtor_a46fb(
            this as *mut __optional_copy_base_unique_ptr_PlainDate_0,
        );
    }
}

impl __optional_move_base_unique_ptr_PlainDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_19441(this: *mut Self) {
        __optional_copy_base_unique_ptr_PlainDateTime_0::__Cr_dtor_54fdd(
            this as *mut __optional_copy_base_unique_ptr_PlainDateTime_0,
        );
    }
}

impl __optional_move_base_unique_ptr_PlainMonthDay_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_84ff2(this: *mut Self) {
        __optional_copy_base_unique_ptr_PlainMonthDay_0::__Cr_dtor_2c1da(
            this as *mut __optional_copy_base_unique_ptr_PlainMonthDay_0,
        );
    }
}

impl __optional_move_base_unique_ptr_PlainTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6b6d7(this: *mut Self) {
        __optional_copy_base_unique_ptr_PlainTime_0::__Cr_dtor_c380c(
            this as *mut __optional_copy_base_unique_ptr_PlainTime_0,
        );
    }
}

impl __optional_move_base_unique_ptr_PlainYearMonth_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8d9ba(this: *mut Self) {
        __optional_copy_base_unique_ptr_PlainYearMonth_0::__Cr_dtor_81345(
            this as *mut __optional_copy_base_unique_ptr_PlainYearMonth_0,
        );
    }
}

impl __optional_move_base_unique_ptr_Provider_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4165e(this: *mut Self) {
        __optional_copy_base_unique_ptr_Provider_0::__Cr_dtor_51b59(
            this as *mut __optional_copy_base_unique_ptr_Provider_0,
        );
    }
}

impl __optional_move_base_unique_ptr_ZonedDateTime_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c70a1(this: *mut Self) {
        __optional_copy_base_unique_ptr_ZonedDateTime_0::__Cr_dtor_e88a4(
            this as *mut __optional_copy_base_unique_ptr_ZonedDateTime_0,
        );
    }
}

impl __optional_move_base_weak_ptr_NativeModule_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_NativeModule_ref(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_copy_base_weak_ptr_NativeModule_0::new_in_place_t_shared_ptr_NativeModule_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dc94d(this: *mut Self) {
        __optional_copy_base_weak_ptr_NativeModule_0::__Cr_dtor_4728a(
            this as *mut __optional_copy_base_weak_ptr_NativeModule_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_weak_ptr_NativeModule_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_weak_ptr_NativeModule_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_weak_ptr_NativeModule_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_weak_ptr_NativeModule::__construct_from_2bbf(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_OwnedRelativeTo_0 {
    #[inline]
    pub unsafe fn new_in_place_t_OwnedRelativeTo_ref(p1: in_place_t, p2: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __optional_copy_base_OwnedRelativeTo_0::new_in_place_t_OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cfc2e(this: *mut Self) {
        __optional_copy_base_OwnedRelativeTo_0::__Cr_dtor_6c3f3(this as *mut __optional_copy_base_OwnedRelativeTo_0);
    }
}

impl __optional_move_base_MicrotasksScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_dd68f(this: *mut Self) {
        __optional_copy_base_MicrotasksScope_0::__Cr_dtor_23d08(this as *mut __optional_copy_base_MicrotasksScope_0);
    }
}

impl __optional_move_base_MutexGuard_0 {
    #[inline]
    pub unsafe fn new_in_place_t_MutexGuard_ref(p1: in_place_t, p2: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __optional_copy_base_MutexGuard_0::new_in_place_t_MutexGuard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_Mutex_ptr_ref(p1: in_place_t, p2: *mut Mutex) -> Self {
        Self {
            base: __optional_copy_base_MutexGuard_0::new_in_place_t_Mutex_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3979b(this: *mut Self) {
        __optional_copy_base_MutexGuard_0::__Cr_dtor_91777(this as *mut __optional_copy_base_MutexGuard_0);
    }
}

impl __optional_move_base_RecursiveMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1791e(this: *mut Self) {
        __optional_copy_base_RecursiveMutexGuard_0::__Cr_dtor_8950c(
            this as *mut __optional_copy_base_RecursiveMutexGuard_0,
        );
    }
}

impl __optional_move_base_SmallVector_ValueNode_ptr_8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_copy_base_SmallVector_ValueNode_ptr_8_0::ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
            this as *mut __optional_copy_base_SmallVector_ValueNode_ptr_8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6c7b5(this: *mut Self) {
        __optional_copy_base_SmallVector_ValueNode_ptr_8_0::__Cr_dtor_2d67e(
            this as *mut __optional_copy_base_SmallVector_ValueNode_ptr_8_0,
        );
    }
}

impl __optional_move_base_SideEffectCheckScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_58cf1(this: *mut Self) {
        __optional_copy_base_SideEffectCheckScope_0::__Cr_dtor_b980f(
            this as *mut __optional_copy_base_SideEffectCheckScope_0,
        );
    }
}

impl __optional_move_base_84da {
    #[inline]
    pub unsafe fn __Cr_dtor_55278(this: *mut Self) {
        __optional_copy_base_b832::__Cr_dtor_d9989(this as *mut __optional_copy_base_b832);
    }
}

impl __optional_move_base_38bf {
    #[inline]
    pub unsafe fn __Cr_dtor_e9b07(this: *mut Self) {
        __optional_copy_base_6f17::__Cr_dtor_f1852(this as *mut __optional_copy_base_6f17);
    }
}

impl __optional_move_base_AllocationCounter_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ad8db(this: *mut Self) {
        __optional_copy_base_AllocationCounter_0::__Cr_dtor_a2894(
            this as *mut __optional_copy_base_AllocationCounter_0,
        );
    }
}

impl __optional_move_base_AllowReindexScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c10dc(this: *mut Self) {
        __optional_copy_base_AllowReindexScope_0::__Cr_dtor_32290(
            this as *mut __optional_copy_base_AllowReindexScope_0,
        );
    }
}

impl __optional_move_base_HeritageParsingScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cf637(this: *mut Self) {
        __optional_copy_base_HeritageParsingScope_0::__Cr_dtor_ef4a8(
            this as *mut __optional_copy_base_HeritageParsingScope_0,
        );
    }
}

impl __optional_move_base_CompactionSpace_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_325f5(this: *mut Self) {
        __optional_copy_base_CompactionSpace_0::__Cr_dtor_2e5bd(this as *mut __optional_copy_base_CompactionSpace_0);
    }
}

impl __optional_move_base_DisableTemporaryObjectTracking_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a30e3(this: *mut Self) {
        __optional_copy_base_DisableTemporaryObjectTracking_0::__Cr_dtor_b7135(
            this as *mut __optional_copy_base_DisableTemporaryObjectTracking_0,
        );
    }
}

impl __optional_move_base_DisallowJavascriptExecution_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ed351(this: *mut Self) {
        __optional_copy_base_DisallowJavascriptExecution_0::__Cr_dtor_f6cf5(
            this as *mut __optional_copy_base_DisallowJavascriptExecution_0,
        );
    }
}

impl __optional_move_base_6013 {
    #[inline]
    pub unsafe fn __Cr_dtor_a3b2c(this: *mut Self) {
        __optional_copy_base_2ab9::__Cr_dtor_0519a(this as *mut __optional_copy_base_2ab9);
    }
}

impl __optional_move_base_EmbedderStackStateScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c0cfb(this: *mut Self) {
        __optional_copy_base_EmbedderStackStateScope_0::__Cr_dtor_b88c5(
            this as *mut __optional_copy_base_EmbedderStackStateScope_0,
        );
    }
}

impl __optional_move_base_FastJsonStringifier_u16_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6bd67(this: *mut Self) {
        __optional_copy_base_FastJsonStringifier_u16_0::__Cr_dtor_54f80(
            this as *mut __optional_copy_base_FastJsonStringifier_u16_0,
        );
    }
}

impl __optional_move_base_GlobalSafepointScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_72463(this: *mut Self) {
        __optional_copy_base_GlobalSafepointScope_0::__Cr_dtor_5d60c(
            this as *mut __optional_copy_base_GlobalSafepointScope_0,
        );
    }
}

impl __optional_move_base_IgnoreLocalGCRequests_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ddc42(this: *mut Self) {
        __optional_copy_base_IgnoreLocalGCRequests_0::__Cr_dtor_1f556(
            this as *mut __optional_copy_base_IgnoreLocalGCRequests_0,
        );
    }
}

impl __optional_move_base_ExceptionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a6e07(this: *mut Self) {
        __optional_copy_base_ExceptionScope_0::__Cr_dtor_ac95e(this as *mut __optional_copy_base_ExceptionScope_0);
    }
}

impl __optional_move_base_IsolateSafepointScope_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_IsolateSafepointScope_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut IsolateSafepointScope,
    ) {
        __optional_copy_base_IsolateSafepointScope_0::ctor_in_place_t_IsolateSafepointScope_ref(
            this as *mut __optional_copy_base_IsolateSafepointScope_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_96a7c(this: *mut Self) {
        __optional_copy_base_IsolateSafepointScope_0::__Cr_dtor_072e8(
            this as *mut __optional_copy_base_IsolateSafepointScope_0,
        );
    }
}

impl __optional_move_base_LinearAreaOriginalData_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1bf68(this: *mut Self) {
        __optional_copy_base_LinearAreaOriginalData_0::__Cr_dtor_cbab6(
            this as *mut __optional_copy_base_LinearAreaOriginalData_0,
        );
    }
}

impl __optional_move_base_MainAllocator_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_65222(this: *mut Self) {
        __optional_copy_base_MainAllocator_0::__Cr_dtor_fc617(this as *mut __optional_copy_base_MainAllocator_0);
    }
}

impl __optional_move_base_Local_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c69a8(this: *mut Self) {
        __optional_copy_base_Local_0::__Cr_dtor_fca17(this as *mut __optional_copy_base_Local_0);
    }
}

impl __optional_move_base_MemoryChunkAllocationResult_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryChunkAllocationResult_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __optional_copy_base_MemoryChunkAllocationResult_0::ctor_in_place_t_MemoryChunkAllocationResult_ref(
            this as *mut __optional_copy_base_MemoryChunkAllocationResult_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2d962(this: *mut Self) {
        __optional_copy_base_MemoryChunkAllocationResult_0::__Cr_dtor_d9d9f(
            this as *mut __optional_copy_base_MemoryChunkAllocationResult_0,
        );
    }
}

impl __optional_move_base_PooledVirtualMemory_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledVirtualMemory_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __optional_copy_base_PooledVirtualMemory_0::ctor_in_place_t_PooledVirtualMemory_ref(
            this as *mut __optional_copy_base_PooledVirtualMemory_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_214a7(this: *mut Self) {
        __optional_copy_base_PooledVirtualMemory_0::__Cr_dtor_5c8ef(
            this as *mut __optional_copy_base_PooledVirtualMemory_0,
        );
    }
}

impl __optional_move_base_OFStream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ffff0(this: *mut Self) {
        __optional_copy_base_OFStream_0::__Cr_dtor_9e93f(this as *mut __optional_copy_base_OFStream_0);
    }
}

impl __optional_move_base_OptionalTimedHistogramScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_16dd0(this: *mut Self) {
        __optional_copy_base_OptionalTimedHistogramScope_0::__Cr_dtor_d9959(
            this as *mut __optional_copy_base_OptionalTimedHistogramScope_0,
        );
    }
}

impl __optional_move_base_ParkedMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_3fdcd(this: *mut Self) {
        __optional_copy_base_ParkedMutexGuard_0::__Cr_dtor_59854(this as *mut __optional_copy_base_ParkedMutexGuard_0);
    }
}

impl __optional_move_base_PooledPage_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledPage_ref(this: *mut Self, p1: in_place_t, p2: *mut PooledPage) {
        __optional_copy_base_PooledPage_0::ctor_in_place_t_PooledPage_ref(
            this as *mut __optional_copy_base_PooledPage_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_47bd7(this: *mut Self) {
        __optional_copy_base_PooledPage_0::__Cr_dtor_755c5(this as *mut __optional_copy_base_PooledPage_0);
    }
}

impl __optional_move_base_RwxMemoryWriteScope_0 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __optional_copy_base_RwxMemoryWriteScope_0::new_in_place_t_i8_array_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ba43b(this: *mut Self) {
        __optional_copy_base_RwxMemoryWriteScope_0::__Cr_dtor_39eb1(
            this as *mut __optional_copy_base_RwxMemoryWriteScope_0,
        );
    }
}

impl __optional_move_base_SafepointScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_49428(this: *mut Self) {
        __optional_copy_base_SafepointScope_0::__Cr_dtor_5c2cc(this as *mut __optional_copy_base_SafepointScope_0);
    }
}

impl __optional_move_base_SetCurrentIsolateScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7a351(this: *mut Self) {
        __optional_copy_base_SetCurrentIsolateScope_0::__Cr_dtor_48009(
            this as *mut __optional_copy_base_SetCurrentIsolateScope_0,
        );
    }
}

impl __optional_move_base_18f8 {
    #[inline]
    pub unsafe fn __Cr_dtor_5493b(this: *mut Self) {
        __optional_copy_base_dfde::__Cr_dtor_06855(this as *mut __optional_copy_base_dfde);
    }
}

impl __optional_move_base_StdoutStream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_63912(this: *mut Self) {
        __optional_copy_base_StdoutStream_0::__Cr_dtor_e938f(this as *mut __optional_copy_base_StdoutStream_0);
    }
}

impl __optional_move_base_FlatContent_0 {
    #[inline]
    pub unsafe fn new_in_place_t_FlatContent_ref(p1: in_place_t, p2: *mut String__FlatContent) -> Self {
        Self {
            base: __optional_copy_base_FlatContent_0::new_in_place_t_FlatContent_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_SuppressDebug_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_09bb9(this: *mut Self) {
        __optional_copy_base_SuppressDebug_0::__Cr_dtor_efa7d(this as *mut __optional_copy_base_SuppressDebug_0);
    }
}

impl __optional_move_base_JitPageReference_0 {
    #[inline]
    pub unsafe fn new_in_place_t_JitPageReference_ref(
        p1: in_place_t,
        p2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self {
            base: __optional_copy_base_JitPageReference_0::new_in_place_t_JitPageReference_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43f6f(this: *mut Self) {
        __optional_copy_base_JitPageReference_0::__Cr_dtor_4e2b4(this as *mut __optional_copy_base_JitPageReference_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_JitPageReference_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_JitPageReference_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_JitPageReference_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_JitPageReference::__construct_from_58ab(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_TimedHistogramScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_d7a74(this: *mut Self) {
        __optional_copy_base_TimedHistogramScope_0::__Cr_dtor_26498(
            this as *mut __optional_copy_base_TimedHistogramScope_0,
        );
    }
}

impl __optional_move_base_UnparkedScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4db89(this: *mut Self) {
        __optional_copy_base_UnparkedScope_0::__Cr_dtor_b288d(this as *mut __optional_copy_base_UnparkedScope_0);
    }
}

impl __optional_move_base_VirtualMemory_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_VirtualMemory_ref(this: *mut Self, p1: in_place_t, p2: *mut VirtualMemory) {
        __optional_copy_base_VirtualMemory_0::ctor_in_place_t_VirtualMemory_ref(
            this as *mut __optional_copy_base_VirtualMemory_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7ad11(this: *mut Self) {
        __optional_copy_base_VirtualMemory_0::__Cr_dtor_a21bb(this as *mut __optional_copy_base_VirtualMemory_0);
    }
}

impl __optional_move_base_Zone_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c298a(this: *mut Self) {
        __optional_copy_base_Zone_0::__Cr_dtor_c8f5d(this as *mut __optional_copy_base_Zone_0);
    }
}

impl __optional_move_base_ZoneMap_i32_i32_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_caed5(this: *mut Self) {
        __optional_copy_base_ZoneMap_i32_i32_0::__Cr_dtor_4e3c8(this as *mut __optional_copy_base_ZoneMap_i32_i32_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_ZoneMap_i32_i32_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ZoneMap_i32_i32_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_ZoneMap_i32_i32_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_ZoneMap_i32_i32::__construct_from_1dba(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_BytecodeOffsetIterator_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b497a(this: *mut Self) {
        __optional_copy_base_BytecodeOffsetIterator_0::__Cr_dtor_b9f75(
            this as *mut __optional_copy_base_BytecodeOffsetIterator_0,
        );
    }
}

impl __optional_move_base_TFDataAndPipeline_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fcc32(this: *mut Self) {
        __optional_copy_base_TFDataAndPipeline_0::__Cr_dtor_293a3(
            this as *mut __optional_copy_base_TFDataAndPipeline_0,
        );
    }
}

impl __optional_move_base_ElementAccessInfo_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_ElementAccessInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut ElementAccessInfo) {
        __optional_copy_base_ElementAccessInfo_0::ctor_in_place_t_ElementAccessInfo_ref(
            this as *mut __optional_copy_base_ElementAccessInfo_0,
            p1,
            p2,
        );
    }
}

impl __optional_move_base_PipelineState_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_copy_base_PipelineState_0::ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
            this as *mut __optional_copy_base_PipelineState_0,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_07cca(this: *mut Self) {
        __optional_copy_base_PipelineState_0::__Cr_dtor_5762c(this as *mut __optional_copy_base_PipelineState_0);
    }
}

impl __optional_move_base_6cae {
    #[inline]
    pub unsafe fn __Cr_dtor_aef09(this: *mut Self) {
        __optional_copy_base_83a6::__Cr_dtor_5da09(this as *mut __optional_copy_base_83a6);
    }
}

impl __optional_move_base_aeba {
    #[inline]
    pub unsafe fn __Cr_dtor_ce767(this: *mut Self) {
        __optional_copy_base_11af::__Cr_dtor_9cea6(this as *mut __optional_copy_base_11af);
    }
}

impl __optional_move_base_9bb3 {
    #[inline]
    pub unsafe fn __Cr_dtor_6cedd(this: *mut Self) {
        __optional_copy_base_114e::__Cr_dtor_c738d(this as *mut __optional_copy_base_114e);
    }
}

impl __optional_move_base_d24b {
    #[inline]
    pub unsafe fn __Cr_dtor_53646(this: *mut Self) {
        __optional_copy_base_7bcc::__Cr_dtor_9f7bb(this as *mut __optional_copy_base_7bcc);
    }
}

impl __optional_move_base_029f {
    #[inline]
    pub unsafe fn __Cr_dtor_bce7e(this: *mut Self) {
        __optional_copy_base_ce1d::__Cr_dtor_cd7c3(this as *mut __optional_copy_base_ce1d);
    }
}

impl __optional_move_base_14d8 {
    #[inline]
    pub unsafe fn __Cr_dtor_39ad4(this: *mut Self) {
        __optional_copy_base_471e::__Cr_dtor_6fa6a(this as *mut __optional_copy_base_471e);
    }
}

impl __optional_move_base_5175 {
    #[inline]
    pub unsafe fn __Cr_dtor_83188(this: *mut Self) {
        __optional_copy_base_dcf0::__Cr_dtor_4803c(this as *mut __optional_copy_base_dcf0);
    }
}

impl __optional_move_base_8d79 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d8e0(this: *mut Self) {
        __optional_copy_base_e754::__Cr_dtor_7d95c(this as *mut __optional_copy_base_e754);
    }
}

impl __optional_move_base_ac87 {
    #[inline]
    pub unsafe fn __Cr_dtor_70b46(this: *mut Self) {
        __optional_copy_base_e4df::__Cr_dtor_4c278(this as *mut __optional_copy_base_e4df);
    }
}

impl __optional_move_base_149f {
    #[inline]
    pub unsafe fn __Cr_dtor_4f7ab(this: *mut Self) {
        __optional_copy_base_ade0::__Cr_dtor_947ad(this as *mut __optional_copy_base_ade0);
    }
}

impl __optional_move_base_3427 {
    #[inline]
    pub unsafe fn __Cr_dtor_bf332(this: *mut Self) {
        __optional_copy_base_9026::__Cr_dtor_b9244(this as *mut __optional_copy_base_9026);
    }
}

impl __optional_move_base_cfdb {
    #[inline]
    pub unsafe fn __Cr_dtor_23c71(this: *mut Self) {
        __optional_copy_base_7ca4::__Cr_dtor_20be1(this as *mut __optional_copy_base_7ca4);
    }
}

impl __optional_move_base_22f9 {
    #[inline]
    pub unsafe fn __Cr_dtor_78932(this: *mut Self) {
        __optional_copy_base_facc::__Cr_dtor_70f89(this as *mut __optional_copy_base_facc);
    }
}

impl __optional_move_base_97a3 {
    #[inline]
    pub unsafe fn __Cr_dtor_72730(this: *mut Self) {
        __optional_copy_base_c03c::__Cr_dtor_fc5a1(this as *mut __optional_copy_base_c03c);
    }
}

impl __optional_move_base_a5e4 {
    #[inline]
    pub unsafe fn __Cr_dtor_bf9f5(this: *mut Self) {
        __optional_copy_base_e567::__Cr_dtor_74d09(this as *mut __optional_copy_base_e567);
    }
}

impl __optional_move_base_f210 {
    #[inline]
    pub unsafe fn __Cr_dtor_a48e7(this: *mut Self) {
        __optional_copy_base_c079::__Cr_dtor_28f0d(this as *mut __optional_copy_base_c079);
    }
}

impl __optional_move_base_f744 {
    #[inline]
    pub unsafe fn __Cr_dtor_01dfa(this: *mut Self) {
        __optional_copy_base_a415::__Cr_dtor_c3a44(this as *mut __optional_copy_base_a415);
    }
}

impl __optional_move_base_4e1f {
    #[inline]
    pub unsafe fn __Cr_dtor_08865(this: *mut Self) {
        __optional_copy_base_ea46::__Cr_dtor_69df8(this as *mut __optional_copy_base_ea46);
    }
}

impl __optional_move_base_5fd5 {
    #[inline]
    pub unsafe fn __Cr_dtor_e5a4d(this: *mut Self) {
        __optional_copy_base_09bc::__Cr_dtor_0a6cc(this as *mut __optional_copy_base_09bc);
    }
}

impl __optional_move_base_ae27 {
    #[inline]
    pub unsafe fn __Cr_dtor_0598c(this: *mut Self) {
        __optional_copy_base_8ac0::__Cr_dtor_43685(this as *mut __optional_copy_base_8ac0);
    }
}

impl __optional_move_base_651b {
    #[inline]
    pub unsafe fn __Cr_dtor_4772d(this: *mut Self) {
        __optional_copy_base_c910::__Cr_dtor_95be0(this as *mut __optional_copy_base_c910);
    }
}

impl __optional_move_base_1201 {
    #[inline]
    pub unsafe fn __Cr_dtor_6fbcc(this: *mut Self) {
        __optional_copy_base_0279::__Cr_dtor_d64c0(this as *mut __optional_copy_base_0279);
    }
}

impl __optional_move_base_4a47 {
    #[inline]
    pub unsafe fn __Cr_dtor_16e18(this: *mut Self) {
        __optional_copy_base_55e2::__Cr_dtor_dcae3(this as *mut __optional_copy_base_55e2);
    }
}

impl __optional_move_base_1efc {
    #[inline]
    pub unsafe fn __Cr_dtor_de8b0(this: *mut Self) {
        __optional_copy_base_3805::__Cr_dtor_6f217(this as *mut __optional_copy_base_3805);
    }
}

impl __optional_move_base_e5b8 {
    #[inline]
    pub unsafe fn __Cr_dtor_6c0a0(this: *mut Self) {
        __optional_copy_base_a89c::__Cr_dtor_54225(this as *mut __optional_copy_base_a89c);
    }
}

impl __optional_move_base_f360 {
    #[inline]
    pub unsafe fn __Cr_dtor_6981b(this: *mut Self) {
        __optional_copy_base_9778::__Cr_dtor_58c30(this as *mut __optional_copy_base_9778);
    }
}

impl __optional_move_base_d46b {
    #[inline]
    pub unsafe fn __Cr_dtor_1ac85(this: *mut Self) {
        __optional_copy_base_ecdd::__Cr_dtor_9e56e(this as *mut __optional_copy_base_ecdd);
    }
}

impl __optional_move_base_MemoryAnalyzer_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_70cd0(this: *mut Self) {
        __optional_copy_base_MemoryAnalyzer_0::__Cr_dtor_9caf0(this as *mut __optional_copy_base_MemoryAnalyzer_0);
    }
}

impl __optional_move_base_PipelineData_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_244d4(this: *mut Self) {
        __optional_copy_base_PipelineData_0::__Cr_dtor_a3c27(this as *mut __optional_copy_base_PipelineData_0);
    }
}

impl __optional_move_base_CodegenComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2626c(this: *mut Self) {
        __optional_copy_base_CodegenComponent_0::__Cr_dtor_03dc6(this as *mut __optional_copy_base_CodegenComponent_0);
    }
}

impl __optional_move_base_GraphComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e3f46(this: *mut Self) {
        __optional_copy_base_GraphComponent_0::__Cr_dtor_14e7b(this as *mut __optional_copy_base_GraphComponent_0);
    }
}

impl __optional_move_base_InstructionComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7b10d(this: *mut Self) {
        __optional_copy_base_InstructionComponent_0::__Cr_dtor_520a5(
            this as *mut __optional_copy_base_InstructionComponent_0,
        );
    }
}

impl __optional_move_base_RegisterComponent_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_af324(this: *mut Self) {
        __optional_copy_base_RegisterComponent_0::__Cr_dtor_cebb5(
            this as *mut __optional_copy_base_RegisterComponent_0,
        );
    }
}

impl __optional_move_base_ContextScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_93f80(this: *mut Self) {
        __optional_copy_base_ContextScope_0::__Cr_dtor_8f592(this as *mut __optional_copy_base_ContextScope_0);
    }
}

impl __optional_move_base_CurrentScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_d5de0(this: *mut Self) {
        __optional_copy_base_CurrentScope_0::__Cr_dtor_aaf8c(this as *mut __optional_copy_base_CurrentScope_0);
    }
}

impl __optional_move_base_HoleCheckElisionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_955fe(this: *mut Self) {
        __optional_copy_base_HoleCheckElisionScope_0::__Cr_dtor_2bc22(
            this as *mut __optional_copy_base_HoleCheckElisionScope_0,
        );
    }
}

impl __optional_move_base_BasicBlockRef_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, p2: *mut BasicBlockRef) {
        __optional_copy_base_BasicBlockRef_0::ctor_in_place_t_BasicBlockRef_ptr_ref(
            this as *mut __optional_copy_base_BasicBlockRef_0,
            p1,
            p2,
        );
    }
}

impl __optional_move_base_MaglevGraphLabellerScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cec85(this: *mut Self) {
        __optional_copy_base_MaglevGraphLabellerScope_0::__Cr_dtor_85b73(
            this as *mut __optional_copy_base_MaglevGraphLabellerScope_0,
        );
    }
}

impl __optional_move_base_LoopInfo_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_LoopInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut MaglevLoopPeeler_LoopInfo) {
        __optional_copy_base_LoopInfo_0::ctor_in_place_t_LoopInfo_ref(
            this as *mut __optional_copy_base_LoopInfo_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3c0d2(this: *mut Self) {
        __optional_copy_base_LoopInfo_0::__Cr_dtor_a7143(this as *mut __optional_copy_base_LoopInfo_0);
    }
}

impl __optional_move_base_Label_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c42b3(this: *mut Self) {
        __optional_copy_base_Label_0::__Cr_dtor_facf7(this as *mut __optional_copy_base_Label_0);
    }
}

impl __optional_move_base_CompileLazyTimingScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e5161(this: *mut Self) {
        __optional_copy_base_CompileLazyTimingScope_0::__Cr_dtor_c5477(
            this as *mut __optional_copy_base_CompileLazyTimingScope_0,
        );
    }
}

impl __optional_move_base_TraceFunctionExit_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_73e85(this: *mut Self) {
        __optional_copy_base_TraceFunctionExit_0::__Cr_dtor_80b63(
            this as *mut __optional_copy_base_TraceFunctionExit_0,
        );
    }
}

impl __optional_move_base_CompilationEnv_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_dd5f5(this: *mut Self) {
        __optional_copy_base_CompilationEnv_0::__Cr_dtor_bf0ef(this as *mut __optional_copy_base_CompilationEnv_0);
    }
}

impl __optional_move_base_GeneratorRecursionScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_29302(this: *mut Self) {
        __optional_copy_base_GeneratorRecursionScope_0::__Cr_dtor_50559(
            this as *mut __optional_copy_base_GeneratorRecursionScope_0,
        );
    }
}

impl __optional_move_base_String16_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_c31c5(this: *mut Self, p1: in_place_t, p2: *const String16) {
        __optional_copy_base_String16_0::__Cr_ctor_in_place_t_String16_ref_ff0dc(
            this as *mut __optional_copy_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_965bc(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_copy_base_String16_0::__Cr_ctor_in_place_t_String16_ref_49ec3(
            this as *mut __optional_copy_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_967db(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_copy_base_String16_0::__Cr_ctor_in_place_t_String16_ref_3d48e(
            this as *mut __optional_copy_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4979b(this: *mut Self) {
        __optional_copy_base_String16_0::__Cr_dtor_0450e(this as *mut __optional_copy_base_String16_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_String16_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_String16_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_String16_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_String16::__construct_from___optional_move_base_String16_0(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl __optional_move_base_Binary_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_bdf7b(this: *mut Self) {
        __optional_copy_base_Binary_0::__Cr_dtor_8e596(this as *mut __optional_copy_base_Binary_0);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_57400(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_string_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_string_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_string::__Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_79690(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_4c2e {
    #[inline]
    pub unsafe fn ctor___optional_move_base_4c2e_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_caf3::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_caf3, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_ZoneVector_pair_Variable_OpIndex::__construct_from_b6fa(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl __Cr___optional_move_base_PendingSplice_0_1318e {
    #[inline]
    pub unsafe fn ctor___optional_move_base_PendingSplice_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_PendingSplice_0_f4889::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_PendingSplice_0_f4889, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_PendingSplice_a3966::__construct_from_480e(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_copy_assign_base_754c9<bool> {
    #[inline]
    pub unsafe fn __Cr_new_1dac7() -> Self { Self { base: __optional_move_base_bool_1::__Cr_new_323c6() } }

    #[inline]
    pub unsafe fn new_in_place_t_bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: __optional_move_base_bool_1::new_in_place_t_bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_231b4(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_bool_1::__Cr_new_in_place_t_i32_ref_c196b(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<*const CompilationDependency> {
    #[inline]
    pub unsafe fn new_in_place_t_FieldConstnessDependency_ptr_ref(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: __optional_move_base_6103::new_in_place_t_FieldConstnessDependency_ptr_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<*const Operator> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_9b757(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_base_const_Operator_ptr_1::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_8f3f5(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedNoWri(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkCompressedNoWri(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedPointerkTaggedNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_51d7f(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_base_const_Operator_ptr_1::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_5930b(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkCompressedNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedSi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedPointerkTaggedSi(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkWord32No(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedPointerkWord32No(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedPoint(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkCompressedPoint(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkCompressedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kCompressedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkCompressedPo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkTaggedPointerNo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkCompressedPointerkTaggedPo(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: __optional_move_base_const_Operator_ptr_1::new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_copy_assign_base_754c9<f64> {
    #[inline]
    pub unsafe fn __Cr_new_dd19a() -> Self { Self { base: __optional_move_base_f64_1::__Cr_new_e594d() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_85bae(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_f64_1::__Cr_new_in_place_t_i32_ref_47b19(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<f32> {
    #[inline]
    pub unsafe fn __Cr_new_3cdf9() -> Self { Self { base: __optional_move_base_f32_1::__Cr_new_c8676() } }
}

impl __Cr___optional_copy_assign_base_754c9<i32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_bc700(p1: in_place_t, p2: u32) -> Self {
        Self { base: __Cr___optional_move_base_Type_1_0381d::__Cr_new_in_place_t_u32_ref_7f995(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<isize> {
    #[inline]
    pub unsafe fn __Cr_new_71e7e() -> Self { Self { base: __optional_move_base_isize_1::__Cr_new_1a530() } }
}

impl __Cr___optional_copy_assign_base_754c9<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_37b08(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_optional_usize_1::__Cr_new_in_place_t_usize_ref_877b1(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_6bcf1(p1: in_place_t, p2: Disambiguation_Value) -> Self {
        Self { base: __optional_move_base_Disambiguation_1::__Cr_new_in_place_t_Value_ref_19997(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_634c7(p1: in_place_t, p2: DisplayCalendar_Value) -> Self {
        Self { base: __optional_move_base_DisplayCalendar_1::__Cr_new_in_place_t_Value_ref_eff99(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_f29af(p1: in_place_t, p2: DisplayOffset_Value) -> Self {
        Self { base: __optional_move_base_DisplayOffset_1::__Cr_new_in_place_t_Value_ref_4d271(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_3c921(p1: in_place_t, p2: DisplayTimeZone_Value) -> Self {
        Self { base: __optional_move_base_DisplayTimeZone_1::__Cr_new_in_place_t_Value_ref_ee7b3(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_d1e70(p1: in_place_t, p2: OffsetDisambiguation_Value) -> Self {
        Self { base: __optional_move_base_OffsetDisambiguation_1::__Cr_new_in_place_t_Value_ref_bcdfc(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<temporal_rs_Unit> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_374d4(p1: in_place_t, p2: Unit_Value) -> Self {
        Self { base: __optional_move_base_Unit_1::__Cr_new_in_place_t_Value_ref_960dd(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<u32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_16251(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_Value_1::__Cr_new_in_place_t_i32_ref_d8d9f(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_44caa(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_Value_1::__Cr_new_in_place_t_usize_ref_3ef6f(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<usize> {
    #[inline]
    pub unsafe fn new_in_place_t_f64_ref(p1: in_place_t, p2: f64) -> Self {
        Self { base: __optional_move_base_ElementOfImplCorpusType_1::new_in_place_t_f64_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_isize_ref(p1: in_place_t, p2: isize) -> Self {
        Self { base: __optional_move_base_ElementOfImplCorpusType_1::new_in_place_t_isize_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_85b39(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_move_base_ElementOfImplCorpusType_1::__Cr_new_in_place_t_u32_ref_57125(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_Map_ref(p1: in_place_t, p2: Handle<Map>) -> Self {
        Self { base: __optional_move_base_DirectHandle_Map_1::new_in_place_t_Handle_Map_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<MaybeDirectHandle<JSArray>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_JSArray_ref(p1: in_place_t, p2: Handle<JSArray>) -> Self {
        Self { base: __optional_move_base_MaybeDirectHandle_JSArray_1::new_in_place_t_Handle_JSArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_DirectHandle_JSArray_ref(p1: in_place_t, p2: DirectHandle<JSArray>) -> Self {
        Self { base: __optional_move_base_MaybeDirectHandle_JSArray_1::new_in_place_t_DirectHandle_JSArray_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<MaybeDirectHandle<String_>> {
    #[inline]
    pub unsafe fn new_in_place_t_MaybeHandle_String__ref(p1: in_place_t, p2: MaybeHandle<String_>) -> Self {
        Self { base: __optional_move_base_MaybeDirectHandle_String__1::new_in_place_t_MaybeHandle_String__ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<internal_PerThreadAssertScopeEmpty_a2f5d<false>> {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_move_base_DisallowGarbageCollection_1::new_in_place_t(p1) }
    }
}

impl __optional_copy_assign_base_ed80 {
    #[inline]
    pub unsafe fn new_in_place_t_Tagged_GlobalDictionary_ref(
        p1: in_place_t,
        p2: internal_Tagged_c3d49<GlobalDictionary>,
    ) -> Self {
        Self { base: __optional_move_base_7688::new_in_place_t_Tagged_GlobalDictionary_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<*mut VariableProxy> {
    #[inline]
    pub unsafe fn new_in_place_t_mutrtcvoid_ref(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: __optional_move_base_VariableProxy_ptr_1::new_in_place_t_mutrtcvoid_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<Type> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Type_ref(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: __Cr___optional_move_base_Type_1_cb762::new_in_place_t_Float64Type_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<*mut ValueNode> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Constant_ptr_ref(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: __optional_move_base_ValueNode_ptr_1::new_in_place_t_Float64Constant_ptr_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<ModuleWireBytes> {
    #[inline]
    pub unsafe fn new_in_place_t_span_const_u8_ref(p1: in_place_t, p2: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self { base: __optional_move_base_ModuleWireBytes_1::new_in_place_t_span_const_u8_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<ValueType> {
    #[inline]
    pub unsafe fn new_in_place_t_IndependentHeapType_ref(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: __optional_move_base_ValueType_1::new_in_place_t_IndependentHeapType_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_IndependentValueType_ref(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: __optional_move_base_ValueType_1::new_in_place_t_IndependentValueType_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_bbc01<StackStartScope, __optional_move_base_StackStartScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2242b(this: *mut Self) {
        __optional_move_base_StackStartScope_0::__Cr_dtor_a104a(this as *mut __optional_move_base_StackStartScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_SweptPageState_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut SweepingState_SweptPageState,
    ) {
        __optional_move_base_SweptPageState_0::ctor_in_place_t_SweptPageState_ref(
            this as *mut __optional_move_base_SweptPageState_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_26098(this: *mut Self) {
        __optional_move_base_SweptPageState_0::__Cr_dtor_6ed76(this as *mut __optional_move_base_SweptPageState_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0> {
    #[inline]
    pub unsafe fn new_in_place_t_HeapBase_ref_AllocationSampler_ref(
        p1: in_place_t,
        p2: *mut HeapBase,
        p3: *mut AllocationSampler,
    ) -> Self {
        Self {
            base: __optional_move_base_CheckedAllocationSampler_0::new_in_place_t_HeapBase_ref_AllocationSampler_ref(
                p1, p2, p3,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a1d92(this: *mut Self) {
        __optional_move_base_CheckedAllocationSampler_0::__Cr_dtor_48992(
            this as *mut __optional_move_base_CheckedAllocationSampler_0,
        );
    }
}

impl __optional_copy_assign_base_InternalScope_0_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c94a4(this: *mut Self) {
        __optional_move_base_InternalScope_0_0_0::__Cr_dtor_f7b8a(
            this as *mut __optional_move_base_InternalScope_0_0_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<UnicodeString, __optional_move_base_UnicodeString_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_UnicodeString_ref(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_move_base_UnicodeString_0::ctor_in_place_t_UnicodeString_ref(
            this as *mut __optional_move_base_UnicodeString_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e29dc(this: *mut Self) {
        __optional_move_base_UnicodeString_0::__Cr_dtor_adf1c(this as *mut __optional_move_base_UnicodeString_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_16d3d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr___optional_move_base_function_fn_0_1039c::__Cr_ctor_in_place_t_Lambda_ref_182ad(
            this as *mut __Cr___optional_move_base_function_fn_0_1039c,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e52df(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_1039c::__Cr_dtor_59ef9(
            this as *mut __Cr___optional_move_base_function_fn_0_1039c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_a033b(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_1039c::__Cr_ctor___optional_move_base_function_fn_0_ref_515fc(
            this as *mut __Cr___optional_move_base_function_fn_0_1039c,
            p1 as *const __Cr___optional_move_base_function_fn_0_1039c,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_ea88f {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_ace58(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor_in_place_t_Lambda_ref_a59e5(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_141d9(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor_in_place_t_Lambda_ref_1ab42(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_3b155(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor_in_place_t_Lambda_ref_049cb(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_d3b25(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor_in_place_t_Lambda_ref_068c0(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_a80ac(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor_in_place_t_Lambda_ref_03d14(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_676ec(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_dtor_62c44(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_345ee(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_8ffec::__Cr_ctor___optional_move_base_function_fn_0_ref_6c830(
            this as *mut __Cr___optional_move_base_function_fn_0_8ffec,
            p1 as *const __Cr___optional_move_base_function_fn_0_8ffec,
        );
    }
}

impl __optional_copy_assign_base_6a71 {
    #[inline]
    pub unsafe fn new_in_place_t_pair_JitPageReference_5d77_ref(
        p1: in_place_t,
        p2: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self {
            base: __optional_move_base_f124::new_in_place_t_pair_JitPageReference_5d77_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0369d(this: *mut Self) {
        __optional_move_base_f124::__Cr_dtor_2dbf7(this as *mut __optional_move_base_f124);
    }
}

impl __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
        p1: in_place_t,
        p2: shared_ptr<WasmWrapperHandle>,
    ) -> Self {
        Self {
            base: __optional_move_base_shared_ptr_WasmWrapperHandle_0::new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2604e(this: *mut Self) {
        __optional_move_base_shared_ptr_WasmWrapperHandle_0::__Cr_dtor_ccfab(
            this as *mut __optional_move_base_shared_ptr_WasmWrapperHandle_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_aa571(this: *mut Self) {
        __optional_move_base_unique_ptr_Duration_0::__Cr_dtor_0637e(
            this as *mut __optional_move_base_unique_ptr_Duration_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ddfd7(this: *mut Self) {
        __optional_move_base_unique_ptr_Instant_0::__Cr_dtor_eb048(
            this as *mut __optional_move_base_unique_ptr_Instant_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3ffd1(this: *mut Self) {
        __optional_move_base_unique_ptr_ParsedDate_0::__Cr_dtor_9d603(
            this as *mut __optional_move_base_unique_ptr_ParsedDate_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_e8fa4(this: *mut Self) {
        __optional_move_base_unique_ptr_ParsedDateTime_0::__Cr_dtor_c6a46(
            this as *mut __optional_move_base_unique_ptr_ParsedDateTime_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        unique_ptr_ParsedZonedDateTime,
        __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_2cd90(this: *mut Self) {
        __optional_move_base_unique_ptr_ParsedZonedDateTime_0::__Cr_dtor_4b6bb(
            this as *mut __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8dbf7(this: *mut Self) {
        __optional_move_base_unique_ptr_PlainDate_0::__Cr_dtor_34902(
            this as *mut __optional_move_base_unique_ptr_PlainDate_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3740f(this: *mut Self) {
        __optional_move_base_unique_ptr_PlainDateTime_0::__Cr_dtor_19441(
            this as *mut __optional_move_base_unique_ptr_PlainDateTime_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_9eee1(this: *mut Self) {
        __optional_move_base_unique_ptr_PlainMonthDay_0::__Cr_dtor_84ff2(
            this as *mut __optional_move_base_unique_ptr_PlainMonthDay_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c543e(this: *mut Self) {
        __optional_move_base_unique_ptr_PlainTime_0::__Cr_dtor_6b6d7(
            this as *mut __optional_move_base_unique_ptr_PlainTime_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_87ceb(this: *mut Self) {
        __optional_move_base_unique_ptr_PlainYearMonth_0::__Cr_dtor_8d9ba(
            this as *mut __optional_move_base_unique_ptr_PlainYearMonth_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f0240(this: *mut Self) {
        __optional_move_base_unique_ptr_Provider_0::__Cr_dtor_4165e(
            this as *mut __optional_move_base_unique_ptr_Provider_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b8055(this: *mut Self) {
        __optional_move_base_unique_ptr_ZonedDateTime_0::__Cr_dtor_c70a1(
            this as *mut __optional_move_base_unique_ptr_ZonedDateTime_0,
        );
    }
}

impl __optional_copy_assign_base_weak_ptr_NativeModule_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_NativeModule_ref(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_move_base_weak_ptr_NativeModule_0::new_in_place_t_shared_ptr_NativeModule_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7851(this: *mut Self) {
        __optional_move_base_weak_ptr_NativeModule_0::__Cr_dtor_dc94d(
            this as *mut __optional_move_base_weak_ptr_NativeModule_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_weak_ptr_NativeModule_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_weak_ptr_NativeModule_0::ctor___optional_move_base_weak_ptr_NativeModule_0_ref(
            this as *mut __optional_move_base_weak_ptr_NativeModule_0,
            p1 as *mut __optional_move_base_weak_ptr_NativeModule_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0> {
    #[inline]
    pub unsafe fn new_in_place_t_OwnedRelativeTo_ref(p1: in_place_t, p2: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __optional_move_base_OwnedRelativeTo_0::new_in_place_t_OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29410(this: *mut Self) {
        __optional_move_base_OwnedRelativeTo_0::__Cr_dtor_cfc2e(this as *mut __optional_move_base_OwnedRelativeTo_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MicrotasksScope, __optional_move_base_MicrotasksScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_47235(this: *mut Self) {
        __optional_move_base_MicrotasksScope_0::__Cr_dtor_dd68f(this as *mut __optional_move_base_MicrotasksScope_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<base_FunctionRef_fn_4e4b8, __Cr___optional_move_base_FunctionRef_fn_1_ff5f8>
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_019ce(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self {
            base: __Cr___optional_move_base_FunctionRef_fn_1_ff5f8::__Cr_new_in_place_t_Lambda_ref_9f02a(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<base_FunctionRef_fn_84929, __Cr___optional_move_base_FunctionRef_fn_1_d0d90>
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_84366(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self {
            base: __Cr___optional_move_base_FunctionRef_fn_1_d0d90::__Cr_new_in_place_t_Lambda_ref_b27c7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_copy_assign_base_MutexGuard_0 {
    #[inline]
    pub unsafe fn new_in_place_t_MutexGuard_ref(p1: in_place_t, p2: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __optional_move_base_MutexGuard_0::new_in_place_t_MutexGuard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_Mutex_ptr_ref(p1: in_place_t, p2: *mut Mutex) -> Self {
        Self {
            base: __optional_move_base_MutexGuard_0::new_in_place_t_Mutex_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f85a0(this: *mut Self) {
        __optional_move_base_MutexGuard_0::__Cr_dtor_3979b(this as *mut __optional_move_base_MutexGuard_0);
    }
}

impl __optional_copy_assign_base_RecursiveMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_5172f(this: *mut Self) {
        __optional_move_base_RecursiveMutexGuard_0::__Cr_dtor_1791e(
            this as *mut __optional_move_base_RecursiveMutexGuard_0,
        );
    }
}

impl __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_move_base_SmallVector_ValueNode_ptr_8_0::ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
            this as *mut __optional_move_base_SmallVector_ValueNode_ptr_8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fbb3d(this: *mut Self) {
        __optional_move_base_SmallVector_ValueNode_ptr_8_0::__Cr_dtor_6c7b5(
            this as *mut __optional_move_base_SmallVector_ValueNode_ptr_8_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_cc062(this: *mut Self) {
        __optional_move_base_SideEffectCheckScope_0::__Cr_dtor_58cf1(
            this as *mut __optional_move_base_SideEffectCheckScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da> {
    #[inline]
    pub unsafe fn __Cr_dtor_cf301(this: *mut Self) {
        __optional_move_base_84da::__Cr_dtor_55278(this as *mut __optional_move_base_84da);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf> {
    #[inline]
    pub unsafe fn __Cr_dtor_2bc51(this: *mut Self) {
        __optional_move_base_38bf::__Cr_dtor_e9b07(this as *mut __optional_move_base_38bf);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<AllocationCounter, __optional_move_base_AllocationCounter_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_763d8(this: *mut Self) {
        __optional_move_base_AllocationCounter_0::__Cr_dtor_ad8db(
            this as *mut __optional_move_base_AllocationCounter_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<AllowReindexScope, __optional_move_base_AllowReindexScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_37a0d(this: *mut Self) {
        __optional_move_base_AllowReindexScope_0::__Cr_dtor_c10dc(
            this as *mut __optional_move_base_AllowReindexScope_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_83f1f(this: *mut Self) {
        __optional_move_base_HeritageParsingScope_0::__Cr_dtor_cf637(
            this as *mut __optional_move_base_HeritageParsingScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CompactionSpace, __optional_move_base_CompactionSpace_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_9e7d7(this: *mut Self) {
        __optional_move_base_CompactionSpace_0::__Cr_dtor_325f5(this as *mut __optional_move_base_CompactionSpace_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        DisableTemporaryObjectTracking,
        __optional_move_base_DisableTemporaryObjectTracking_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_46d44(this: *mut Self) {
        __optional_move_base_DisableTemporaryObjectTracking_0::__Cr_dtor_a30e3(
            this as *mut __optional_move_base_DisableTemporaryObjectTracking_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        DisallowJavascriptExecution,
        __optional_move_base_DisallowJavascriptExecution_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_ca983(this: *mut Self) {
        __optional_move_base_DisallowJavascriptExecution_0::__Cr_dtor_ed351(
            this as *mut __optional_move_base_DisallowJavascriptExecution_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013> {
    #[inline]
    pub unsafe fn __Cr_dtor_f519e(this: *mut Self) {
        __optional_move_base_6013::__Cr_dtor_a3b2c(this as *mut __optional_move_base_6013);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_68296(this: *mut Self) {
        __optional_move_base_EmbedderStackStateScope_0::__Cr_dtor_c0cfb(
            this as *mut __optional_move_base_EmbedderStackStateScope_0,
        );
    }
}

impl __optional_copy_assign_base_FastJsonStringifier_u16_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_28474(this: *mut Self) {
        __optional_move_base_FastJsonStringifier_u16_0::__Cr_dtor_6bd67(
            this as *mut __optional_move_base_FastJsonStringifier_u16_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_27af3(this: *mut Self) {
        __optional_move_base_GlobalSafepointScope_0::__Cr_dtor_72463(
            this as *mut __optional_move_base_GlobalSafepointScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_08eb6(this: *mut Self) {
        __optional_move_base_IgnoreLocalGCRequests_0::__Cr_dtor_ddc42(
            this as *mut __optional_move_base_IgnoreLocalGCRequests_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5af40(this: *mut Self) {
        __optional_move_base_ExceptionScope_0::__Cr_dtor_a6e07(this as *mut __optional_move_base_ExceptionScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_IsolateSafepointScope_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut IsolateSafepointScope,
    ) {
        __optional_move_base_IsolateSafepointScope_0::ctor_in_place_t_IsolateSafepointScope_ref(
            this as *mut __optional_move_base_IsolateSafepointScope_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7171e(this: *mut Self) {
        __optional_move_base_IsolateSafepointScope_0::__Cr_dtor_96a7c(
            this as *mut __optional_move_base_IsolateSafepointScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8f3a9(this: *mut Self) {
        __optional_move_base_LinearAreaOriginalData_0::__Cr_dtor_1bf68(
            this as *mut __optional_move_base_LinearAreaOriginalData_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MainAllocator, __optional_move_base_MainAllocator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dd408(this: *mut Self) {
        __optional_move_base_MainAllocator_0::__Cr_dtor_65222(this as *mut __optional_move_base_MainAllocator_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MarkingWorklists_Local, __optional_move_base_Local_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_41e03(this: *mut Self) {
        __optional_move_base_Local_0::__Cr_dtor_c69a8(this as *mut __optional_move_base_Local_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        MemoryAllocator_MemoryChunkAllocationResult,
        __optional_move_base_MemoryChunkAllocationResult_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryChunkAllocationResult_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __optional_move_base_MemoryChunkAllocationResult_0::ctor_in_place_t_MemoryChunkAllocationResult_ref(
            this as *mut __optional_move_base_MemoryChunkAllocationResult_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7d45(this: *mut Self) {
        __optional_move_base_MemoryChunkAllocationResult_0::__Cr_dtor_2d962(
            this as *mut __optional_move_base_MemoryChunkAllocationResult_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>
{
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledVirtualMemory_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __optional_move_base_PooledVirtualMemory_0::ctor_in_place_t_PooledVirtualMemory_ref(
            this as *mut __optional_move_base_PooledVirtualMemory_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_27a7d(this: *mut Self) {
        __optional_move_base_PooledVirtualMemory_0::__Cr_dtor_214a7(
            this as *mut __optional_move_base_PooledVirtualMemory_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<OFStream, __optional_move_base_OFStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_15bbf(this: *mut Self) {
        __optional_move_base_OFStream_0::__Cr_dtor_ffff0(this as *mut __optional_move_base_OFStream_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        OptionalTimedHistogramScope,
        __optional_move_base_OptionalTimedHistogramScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_563f0(this: *mut Self) {
        __optional_move_base_OptionalTimedHistogramScope_0::__Cr_dtor_16dd0(
            this as *mut __optional_move_base_OptionalTimedHistogramScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_cfc44(this: *mut Self) {
        __optional_move_base_ParkedMutexGuard_0::__Cr_dtor_3fdcd(this as *mut __optional_move_base_ParkedMutexGuard_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<PooledPage, __optional_move_base_PooledPage_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledPage_ref(this: *mut Self, p1: in_place_t, p2: *mut PooledPage) {
        __optional_move_base_PooledPage_0::ctor_in_place_t_PooledPage_ref(
            this as *mut __optional_move_base_PooledPage_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_202f6(this: *mut Self) {
        __optional_move_base_PooledPage_0::__Cr_dtor_47bd7(this as *mut __optional_move_base_PooledPage_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0> {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __optional_move_base_RwxMemoryWriteScope_0::new_in_place_t_i8_array_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_13053(this: *mut Self) {
        __optional_move_base_RwxMemoryWriteScope_0::__Cr_dtor_ba43b(
            this as *mut __optional_move_base_RwxMemoryWriteScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SafepointScope, __optional_move_base_SafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_6fba9(this: *mut Self) {
        __optional_move_base_SafepointScope_0::__Cr_dtor_49428(this as *mut __optional_move_base_SafepointScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_401d9(this: *mut Self) {
        __optional_move_base_SetCurrentIsolateScope_0::__Cr_dtor_7a351(
            this as *mut __optional_move_base_SetCurrentIsolateScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8> {
    #[inline]
    pub unsafe fn __Cr_dtor_08dda(this: *mut Self) {
        __optional_move_base_18f8::__Cr_dtor_5493b(this as *mut __optional_move_base_18f8);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<StdoutStream, __optional_move_base_StdoutStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c72ef(this: *mut Self) {
        __optional_move_base_StdoutStream_0::__Cr_dtor_63912(this as *mut __optional_move_base_StdoutStream_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<String__FlatContent, __optional_move_base_FlatContent_0> {
    #[inline]
    pub unsafe fn new_in_place_t_FlatContent_ref(p1: in_place_t, p2: *mut String__FlatContent) -> Self {
        Self {
            base: __optional_move_base_FlatContent_0::new_in_place_t_FlatContent_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SuppressDebug, __optional_move_base_SuppressDebug_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ee4c7(this: *mut Self) {
        __optional_move_base_SuppressDebug_0::__Cr_dtor_09bb9(this as *mut __optional_move_base_SuppressDebug_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0> {
    #[inline]
    pub unsafe fn new_in_place_t_JitPageReference_ref(
        p1: in_place_t,
        p2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self {
            base: __optional_move_base_JitPageReference_0::new_in_place_t_JitPageReference_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_db88e(this: *mut Self) {
        __optional_move_base_JitPageReference_0::__Cr_dtor_43f6f(this as *mut __optional_move_base_JitPageReference_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_JitPageReference_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_JitPageReference_0::ctor___optional_move_base_JitPageReference_0_ref(
            this as *mut __optional_move_base_JitPageReference_0,
            p1 as *mut __optional_move_base_JitPageReference_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b2f48(this: *mut Self) {
        __optional_move_base_TimedHistogramScope_0::__Cr_dtor_d7a74(
            this as *mut __optional_move_base_TimedHistogramScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<UnparkedScope, __optional_move_base_UnparkedScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_10b16(this: *mut Self) {
        __optional_move_base_UnparkedScope_0::__Cr_dtor_4db89(this as *mut __optional_move_base_UnparkedScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<VirtualMemory, __optional_move_base_VirtualMemory_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_VirtualMemory_ref(this: *mut Self, p1: in_place_t, p2: *mut VirtualMemory) {
        __optional_move_base_VirtualMemory_0::ctor_in_place_t_VirtualMemory_ref(
            this as *mut __optional_move_base_VirtualMemory_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0f69(this: *mut Self) {
        __optional_move_base_VirtualMemory_0::__Cr_dtor_7ad11(this as *mut __optional_move_base_VirtualMemory_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c2bff(this: *mut Self) {
        __optional_move_base_Zone_0::__Cr_dtor_c298a(this as *mut __optional_move_base_Zone_0);
    }
}

impl __optional_copy_assign_base_ZoneMap_i32_i32_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c3395(this: *mut Self) {
        __optional_move_base_ZoneMap_i32_i32_0::__Cr_dtor_caed5(this as *mut __optional_move_base_ZoneMap_i32_i32_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_ZoneMap_i32_i32_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ZoneMap_i32_i32_0::ctor___optional_move_base_ZoneMap_i32_i32_0_ref(
            this as *mut __optional_move_base_ZoneMap_i32_i32_0,
            p1 as *mut __optional_move_base_ZoneMap_i32_i32_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7a7ad(this: *mut Self) {
        __optional_move_base_BytecodeOffsetIterator_0::__Cr_dtor_b497a(
            this as *mut __optional_move_base_BytecodeOffsetIterator_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        CodeAssemblerCompilationJob_TFDataAndPipeline,
        __optional_move_base_TFDataAndPipeline_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_04bca(this: *mut Self) {
        __optional_move_base_TFDataAndPipeline_0::__Cr_dtor_fcc32(
            this as *mut __optional_move_base_TFDataAndPipeline_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_ElementAccessInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut ElementAccessInfo) {
        __optional_move_base_ElementAccessInfo_0::ctor_in_place_t_ElementAccessInfo_ref(
            this as *mut __optional_move_base_ElementAccessInfo_0,
            p1,
            p2,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>
{
    #[inline]
    pub unsafe fn ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_move_base_PipelineState_0::ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
            this as *mut __optional_move_base_PipelineState_0,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_30aa8(this: *mut Self) {
        __optional_move_base_PipelineState_0::__Cr_dtor_07cca(this as *mut __optional_move_base_PipelineState_0);
    }
}

impl __optional_copy_assign_base_0902 {
    #[inline]
    pub unsafe fn __Cr_dtor_3a3b9(this: *mut Self) {
        __optional_move_base_6cae::__Cr_dtor_aef09(this as *mut __optional_move_base_6cae);
    }
}

impl __optional_copy_assign_base_8362 {
    #[inline]
    pub unsafe fn __Cr_dtor_b9c1b(this: *mut Self) {
        __optional_move_base_aeba::__Cr_dtor_ce767(this as *mut __optional_move_base_aeba);
    }
}

impl __optional_copy_assign_base_fb7c {
    #[inline]
    pub unsafe fn __Cr_dtor_05961(this: *mut Self) {
        __optional_move_base_9bb3::__Cr_dtor_6cedd(this as *mut __optional_move_base_9bb3);
    }
}

impl __optional_copy_assign_base_673a {
    #[inline]
    pub unsafe fn __Cr_dtor_f0754(this: *mut Self) {
        __optional_move_base_d24b::__Cr_dtor_53646(this as *mut __optional_move_base_d24b);
    }
}

impl __optional_copy_assign_base_7d9c {
    #[inline]
    pub unsafe fn __Cr_dtor_53eac(this: *mut Self) {
        __optional_move_base_029f::__Cr_dtor_bce7e(this as *mut __optional_move_base_029f);
    }
}

impl __optional_copy_assign_base_d2be {
    #[inline]
    pub unsafe fn __Cr_dtor_f7f08(this: *mut Self) {
        __optional_move_base_14d8::__Cr_dtor_39ad4(this as *mut __optional_move_base_14d8);
    }
}

impl __optional_copy_assign_base_9f22 {
    #[inline]
    pub unsafe fn __Cr_dtor_c53ba(this: *mut Self) {
        __optional_move_base_5175::__Cr_dtor_83188(this as *mut __optional_move_base_5175);
    }
}

impl __optional_copy_assign_base_7bdd {
    #[inline]
    pub unsafe fn __Cr_dtor_28f79(this: *mut Self) {
        __optional_move_base_8d79::__Cr_dtor_5d8e0(this as *mut __optional_move_base_8d79);
    }
}

impl __optional_copy_assign_base_368c {
    #[inline]
    pub unsafe fn __Cr_dtor_68ba6(this: *mut Self) {
        __optional_move_base_ac87::__Cr_dtor_70b46(this as *mut __optional_move_base_ac87);
    }
}

impl __optional_copy_assign_base_3f60 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b5ca(this: *mut Self) {
        __optional_move_base_149f::__Cr_dtor_4f7ab(this as *mut __optional_move_base_149f);
    }
}

impl __optional_copy_assign_base_ee70 {
    #[inline]
    pub unsafe fn __Cr_dtor_d9f28(this: *mut Self) {
        __optional_move_base_3427::__Cr_dtor_bf332(this as *mut __optional_move_base_3427);
    }
}

impl __optional_copy_assign_base_da4a {
    #[inline]
    pub unsafe fn __Cr_dtor_2d820(this: *mut Self) {
        __optional_move_base_cfdb::__Cr_dtor_23c71(this as *mut __optional_move_base_cfdb);
    }
}

impl __optional_copy_assign_base_c9cd {
    #[inline]
    pub unsafe fn __Cr_dtor_9b99b(this: *mut Self) {
        __optional_move_base_22f9::__Cr_dtor_78932(this as *mut __optional_move_base_22f9);
    }
}

impl __optional_copy_assign_base_f2e3 {
    #[inline]
    pub unsafe fn __Cr_dtor_32ba7(this: *mut Self) {
        __optional_move_base_97a3::__Cr_dtor_72730(this as *mut __optional_move_base_97a3);
    }
}

impl __optional_copy_assign_base_ff29 {
    #[inline]
    pub unsafe fn __Cr_dtor_b50b2(this: *mut Self) {
        __optional_move_base_a5e4::__Cr_dtor_bf9f5(this as *mut __optional_move_base_a5e4);
    }
}

impl __optional_copy_assign_base_3c78 {
    #[inline]
    pub unsafe fn __Cr_dtor_988b7(this: *mut Self) {
        __optional_move_base_f210::__Cr_dtor_a48e7(this as *mut __optional_move_base_f210);
    }
}

impl __optional_copy_assign_base_fd6b {
    #[inline]
    pub unsafe fn __Cr_dtor_905f6(this: *mut Self) {
        __optional_move_base_f744::__Cr_dtor_01dfa(this as *mut __optional_move_base_f744);
    }
}

impl __optional_copy_assign_base_f4d9 {
    #[inline]
    pub unsafe fn __Cr_dtor_2f708(this: *mut Self) {
        __optional_move_base_4e1f::__Cr_dtor_08865(this as *mut __optional_move_base_4e1f);
    }
}

impl __optional_copy_assign_base_5d77 {
    #[inline]
    pub unsafe fn __Cr_dtor_86244(this: *mut Self) {
        __optional_move_base_5fd5::__Cr_dtor_e5a4d(this as *mut __optional_move_base_5fd5);
    }
}

impl __optional_copy_assign_base_7650 {
    #[inline]
    pub unsafe fn __Cr_dtor_af32b(this: *mut Self) {
        __optional_move_base_ae27::__Cr_dtor_0598c(this as *mut __optional_move_base_ae27);
    }
}

impl __optional_copy_assign_base_829c {
    #[inline]
    pub unsafe fn __Cr_dtor_19469(this: *mut Self) {
        __optional_move_base_651b::__Cr_dtor_4772d(this as *mut __optional_move_base_651b);
    }
}

impl __optional_copy_assign_base_7f76 {
    #[inline]
    pub unsafe fn __Cr_dtor_17e36(this: *mut Self) {
        __optional_move_base_1201::__Cr_dtor_6fbcc(this as *mut __optional_move_base_1201);
    }
}

impl __optional_copy_assign_base_18b4 {
    #[inline]
    pub unsafe fn __Cr_dtor_142cc(this: *mut Self) {
        __optional_move_base_4a47::__Cr_dtor_16e18(this as *mut __optional_move_base_4a47);
    }
}

impl __optional_copy_assign_base_3f5a {
    #[inline]
    pub unsafe fn __Cr_dtor_da7e4(this: *mut Self) {
        __optional_move_base_1efc::__Cr_dtor_de8b0(this as *mut __optional_move_base_1efc);
    }
}

impl __optional_copy_assign_base_6700 {
    #[inline]
    pub unsafe fn __Cr_dtor_15277(this: *mut Self) {
        __optional_move_base_e5b8::__Cr_dtor_6c0a0(this as *mut __optional_move_base_e5b8);
    }
}

impl __optional_copy_assign_base_31e3 {
    #[inline]
    pub unsafe fn __Cr_dtor_6270a(this: *mut Self) {
        __optional_move_base_f360::__Cr_dtor_6981b(this as *mut __optional_move_base_f360);
    }
}

impl __optional_copy_assign_base_c3c9 {
    #[inline]
    pub unsafe fn __Cr_dtor_48949(this: *mut Self) {
        __optional_move_base_d46b::__Cr_dtor_1ac85(this as *mut __optional_move_base_d46b);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c9d43(this: *mut Self) {
        __optional_move_base_MemoryAnalyzer_0::__Cr_dtor_70cd0(this as *mut __optional_move_base_MemoryAnalyzer_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<PipelineData, __optional_move_base_PipelineData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_75b50(this: *mut Self) {
        __optional_move_base_PipelineData_0::__Cr_dtor_244d4(this as *mut __optional_move_base_PipelineData_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CodegenComponent, __optional_move_base_CodegenComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_431a7(this: *mut Self) {
        __optional_move_base_CodegenComponent_0::__Cr_dtor_2626c(this as *mut __optional_move_base_CodegenComponent_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<GraphComponent, __optional_move_base_GraphComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8e385(this: *mut Self) {
        __optional_move_base_GraphComponent_0::__Cr_dtor_e3f46(this as *mut __optional_move_base_GraphComponent_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<InstructionComponent, __optional_move_base_InstructionComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5e781(this: *mut Self) {
        __optional_move_base_InstructionComponent_0::__Cr_dtor_7b10d(
            this as *mut __optional_move_base_InstructionComponent_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<RegisterComponent, __optional_move_base_RegisterComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f31a7(this: *mut Self) {
        __optional_move_base_RegisterComponent_0::__Cr_dtor_af324(
            this as *mut __optional_move_base_RegisterComponent_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0731b(this: *mut Self) {
        __optional_move_base_ContextScope_0::__Cr_dtor_93f80(this as *mut __optional_move_base_ContextScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2ea2d(this: *mut Self) {
        __optional_move_base_CurrentScope_0::__Cr_dtor_d5de0(this as *mut __optional_move_base_CurrentScope_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        BytecodeGenerator_HoleCheckElisionScope,
        __optional_move_base_HoleCheckElisionScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_52f3b(this: *mut Self) {
        __optional_move_base_HoleCheckElisionScope_0::__Cr_dtor_955fe(
            this as *mut __optional_move_base_HoleCheckElisionScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<BasicBlockRef, __optional_move_base_BasicBlockRef_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, p2: *mut BasicBlockRef) {
        __optional_move_base_BasicBlockRef_0::ctor_in_place_t_BasicBlockRef_ptr_ref(
            this as *mut __optional_move_base_BasicBlockRef_0,
            p1,
            p2,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d7d91(this: *mut Self) {
        __optional_move_base_MaglevGraphLabellerScope_0::__Cr_dtor_cec85(
            this as *mut __optional_move_base_MaglevGraphLabellerScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_LoopInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut MaglevLoopPeeler_LoopInfo) {
        __optional_move_base_LoopInfo_0::ctor_in_place_t_LoopInfo_ref(
            this as *mut __optional_move_base_LoopInfo_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_73d23(this: *mut Self) {
        __optional_move_base_LoopInfo_0::__Cr_dtor_3c0d2(this as *mut __optional_move_base_LoopInfo_0);
    }
}

impl __optional_copy_assign_base_Label_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_51a34(this: *mut Self) {
        __optional_move_base_Label_0::__Cr_dtor_c42b3(this as *mut __optional_move_base_Label_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0791e(this: *mut Self) {
        __optional_move_base_CompileLazyTimingScope_0::__Cr_dtor_e5161(
            this as *mut __optional_move_base_CompileLazyTimingScope_0,
        );
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_a33a3(this: *mut Self) {
        __optional_move_base_TraceFunctionExit_0::__Cr_dtor_73e85(
            this as *mut __optional_move_base_TraceFunctionExit_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CompilationEnv, __optional_move_base_CompilationEnv_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_81882(this: *mut Self) {
        __optional_move_base_CompilationEnv_0::__Cr_dtor_dd5f5(this as *mut __optional_move_base_CompilationEnv_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        BodyGen_GeneratorRecursionScope,
        __optional_move_base_GeneratorRecursionScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_7affd(this: *mut Self) {
        __optional_move_base_GeneratorRecursionScope_0::__Cr_dtor_29302(
            this as *mut __optional_move_base_GeneratorRecursionScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_ab3c9(this: *mut Self, p1: in_place_t, p2: *const String16) {
        __optional_move_base_String16_0::__Cr_ctor_in_place_t_String16_ref_c31c5(
            this as *mut __optional_move_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_2f4e2(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_move_base_String16_0::__Cr_ctor_in_place_t_String16_ref_967db(
            this as *mut __optional_move_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_91421(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __optional_move_base_String16_0::__Cr_ctor_in_place_t_String16_ref_965bc(
            this as *mut __optional_move_base_String16_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d148d(this: *mut Self) {
        __optional_move_base_String16_0::__Cr_dtor_4979b(this as *mut __optional_move_base_String16_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_String16_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_String16_0::ctor___optional_move_base_String16_0_ref(
            this as *mut __optional_move_base_String16_0,
            p1 as *mut __optional_move_base_String16_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Binary, __optional_move_base_Binary_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b6a33(this: *mut Self) {
        __optional_move_base_Binary_0::__Cr_dtor_bdf7b(this as *mut __optional_move_base_Binary_0);
    }
}

impl __optional_copy_assign_base_WriteBarrierPromise_0 {
    #[inline]
    pub unsafe fn __Cr_new_22444() -> Self {
        Self {
            base: __Cr___optional_move_base_2a4f5::<
                InstructionStream_WriteBarrierPromise,
                __optional_copy_base_WriteBarrierPromise_0,
            >::__Cr_new_5b97f(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_bc97b(this: *mut Self, p1: *mut Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_57400(
            this as *mut __optional_move_base_string_0,
            p1 as *mut __optional_move_base_string_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e> {
    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_b780_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_4c2e::ctor___optional_move_base_4c2e_ref(
            this as *mut __optional_move_base_4c2e,
            p1 as *mut __optional_move_base_4c2e,
        );
    }
}

impl __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b {
    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_PendingSplice_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_PendingSplice_0_1318e::ctor___optional_move_base_PendingSplice_0_ref(
            this as *mut __Cr___optional_move_base_PendingSplice_0_1318e,
            p1 as *mut __Cr___optional_move_base_PendingSplice_0_1318e,
        );
    }
}

impl __Cr___optional_move_assign_base_0df29<bool> {
    #[inline]
    pub unsafe fn new_in_place_t_bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<bool>::new_in_place_t_bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_49dec(p1: in_place_t, p2: i32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<bool>::__Cr_new_in_place_t_i32_ref_231b4(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_e1d08() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<bool>::__Cr_new_1dac7() }
    }
}

impl __Cr___optional_move_assign_base_0df29<*const CompilationDependency> {
    #[inline]
    pub unsafe fn new_in_place_t_FieldConstnessDependency_ptr_ref(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const CompilationDependency>::new_in_place_t_FieldConstnessDependency_ptr_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<*const Operator> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_84936(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_9b757(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedNoWri(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedNoWri(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedNo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StorePairkCompressedPointerkCompress_f8367(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_51d7f(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedNo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedSi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedSi(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkWord32No(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkWord32No(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkCompressedPoint(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedPoint(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedPointer(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedPointer(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedPointerNo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedPointerNo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkCompressedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedPo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedPointerNo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedPointerNo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedPoi(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedPoi(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkTaggedSignedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedSignedNoW(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedkWord32NoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedkWord32NoWriteBa(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedSigned(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedSigned(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkCompressedPointerkTaggedPo(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedPo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkCompressedNoW(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedNoW(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkWord32kCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedNoWriteBa(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedPointerkTaggedPointe(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedPointe(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(
        p1: in_place_t,
        p2: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<f64> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_f645f(p1: in_place_t, p2: i32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<f64>::__Cr_new_in_place_t_i32_ref_85bae(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_a99fa() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<f64>::__Cr_new_dd19a() }
    }
}

impl __Cr___optional_move_assign_base_0df29<f32> {
    #[inline]
    pub unsafe fn __Cr_new_47345() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<f32>::__Cr_new_3cdf9() }
    }
}

impl __Cr___optional_move_assign_base_0df29<i32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_f2ad9(p1: in_place_t, p2: u32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<i32>::__Cr_new_in_place_t_u32_ref_bc700(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<isize> {
    #[inline]
    pub unsafe fn __Cr_new_ebaa7() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<isize>::__Cr_new_71e7e() }
    }
}

impl __Cr___optional_move_assign_base_0df29<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_82996(p1: in_place_t, p2: usize) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<__Cr_optional_15d95<usize>>::__Cr_new_in_place_t_usize_ref_37b08(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_07439(p1: in_place_t, p2: Disambiguation_Value) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_Disambiguation>::__Cr_new_in_place_t_Value_ref_6bcf1(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_5c635(p1: in_place_t, p2: DisplayCalendar_Value) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_DisplayCalendar>::__Cr_new_in_place_t_Value_ref_634c7(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_bc777(p1: in_place_t, p2: DisplayOffset_Value) -> Self {
        Self {
            base:
                __Cr___optional_copy_assign_base_754c9::<temporal_rs_DisplayOffset>::__Cr_new_in_place_t_Value_ref_f29af(
                    p1, p2,
                ),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_eb64c(p1: in_place_t, p2: DisplayTimeZone_Value) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_DisplayTimeZone>::__Cr_new_in_place_t_Value_ref_3c921(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_15930(p1: in_place_t, p2: OffsetDisambiguation_Value) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_OffsetDisambiguation>::__Cr_new_in_place_t_Value_ref_d1e70(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<temporal_rs_Unit> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_4de84(p1: in_place_t, p2: Unit_Value) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_Unit>::__Cr_new_in_place_t_Value_ref_374d4(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<u32> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_388ed(p1: in_place_t, p2: i32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<u32>::__Cr_new_in_place_t_i32_ref_16251(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_54e26(p1: in_place_t, p2: usize) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<u32>::__Cr_new_in_place_t_usize_ref_44caa(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<usize> {
    #[inline]
    pub unsafe fn new_in_place_t_f64_ref(p1: in_place_t, p2: f64) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<usize>::new_in_place_t_f64_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_isize_ref(p1: in_place_t, p2: isize) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<usize>::new_in_place_t_isize_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_u32_ref_86bde(p1: in_place_t, p2: u32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<usize>::__Cr_new_in_place_t_u32_ref_85b39(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_Map_ref(p1: in_place_t, p2: Handle<Map>) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<DirectHandle<Map>>::new_in_place_t_Handle_Map_ref(p1, p2),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<MaybeDirectHandle<JSArray>> {
    #[inline]
    pub unsafe fn new_in_place_t_Handle_JSArray_ref(p1: in_place_t, p2: Handle<JSArray>) -> Self {
        Self {
            base:
                __Cr___optional_copy_assign_base_754c9::<MaybeDirectHandle<JSArray>>::new_in_place_t_Handle_JSArray_ref(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_DirectHandle_JSArray_ref(p1: in_place_t, p2: DirectHandle<JSArray>) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<MaybeDirectHandle<JSArray>>::new_in_place_t_DirectHandle_JSArray_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<MaybeDirectHandle<String_>> {
    #[inline]
    pub unsafe fn new_in_place_t_MaybeHandle_String__ref(p1: in_place_t, p2: MaybeHandle<String_>) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<MaybeDirectHandle<String_>>::new_in_place_t_MaybeHandle_String__ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<internal_PerThreadAssertScopeEmpty_a2f5d<false>> {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::new_in_place_t(p1) }
    }
}

impl __optional_move_assign_base_5a20 {
    #[inline]
    pub unsafe fn new_in_place_t_Tagged_GlobalDictionary_ref(
        p1: in_place_t,
        p2: internal_Tagged_c3d49<GlobalDictionary>,
    ) -> Self {
        Self { base: __optional_copy_assign_base_ed80::new_in_place_t_Tagged_GlobalDictionary_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<*mut VariableProxy> {
    #[inline]
    pub unsafe fn new_in_place_t_mutrtcvoid_ref(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<*mut VariableProxy>::new_in_place_t_mutrtcvoid_ref(p1, p2),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<Type> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Type_ref(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<Type>::new_in_place_t_Float64Type_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<*mut ValueNode> {
    #[inline]
    pub unsafe fn new_in_place_t_Float64Constant_ptr_ref(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<*mut ValueNode>::new_in_place_t_Float64Constant_ptr_ref(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<ModuleWireBytes> {
    #[inline]
    pub unsafe fn new_in_place_t_span_const_u8_ref(p1: in_place_t, p2: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<ModuleWireBytes>::new_in_place_t_span_const_u8_ref(p1, p2),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<ValueType> {
    #[inline]
    pub unsafe fn new_in_place_t_IndependentHeapType_ref(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<ValueType>::new_in_place_t_IndependentHeapType_ref(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_IndependentValueType_ref(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<ValueType>::new_in_place_t_IndependentValueType_ref(p1, p2),
        }
    }
}

impl __Cr___optional_move_assign_base_a32dd<StackStartScope, __optional_move_base_StackStartScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_06ca4(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<StackStartScope, __optional_move_base_StackStartScope_0>::__Cr_dtor_2242b(this as *mut __Cr___optional_copy_assign_base_bbc01<StackStartScope, __optional_move_base_StackStartScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_SweptPageState_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut SweepingState_SweptPageState,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::ctor_in_place_t_SweptPageState_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_de6a9(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_dtor_26098(this as *mut __Cr___optional_copy_assign_base_bbc01<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0> {
    #[inline]
    pub unsafe fn new_in_place_t_HeapBase_ref_AllocationSampler_ref(
        p1: in_place_t,
        p2: *mut HeapBase,
        p3: *mut AllocationSampler,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                CheckedAllocationSampler,
                __optional_move_base_CheckedAllocationSampler_0,
            >::new_in_place_t_HeapBase_ref_AllocationSampler_ref(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_833e4(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            CheckedAllocationSampler,
            __optional_move_base_CheckedAllocationSampler_0,
        >::__Cr_dtor_a1d92(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                CheckedAllocationSampler,
                __optional_move_base_CheckedAllocationSampler_0,
            >,
        );
    }
}

impl __optional_move_assign_base_InternalScope_0_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_334d2(this: *mut Self) {
        __optional_copy_assign_base_InternalScope_0_0_0::__Cr_dtor_c94a4(
            this as *mut __optional_copy_assign_base_InternalScope_0_0_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<UnicodeString, __optional_move_base_UnicodeString_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_UnicodeString_ref(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __Cr___optional_copy_assign_base_bbc01::<UnicodeString, __optional_move_base_UnicodeString_0>::ctor_in_place_t_UnicodeString_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<UnicodeString, __optional_move_base_UnicodeString_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_168ce(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_dtor_e29dc(
            this as *mut __Cr___optional_copy_assign_base_bbc01<UnicodeString, __optional_move_base_UnicodeString_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_02bd7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_ctor_in_place_t_Lambda_ref_16d3d(this as *mut __Cr___optional_copy_assign_base_bbc01<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_21557(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_dtor_e52df(this as *mut __Cr___optional_copy_assign_base_bbc01<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_abf50(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_bbc01::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_a033b(this as *mut __Cr___optional_copy_assign_base_bbc01<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>, __opt as *const __Cr___optional_copy_assign_base_bbc01<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_5090a {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_a32e7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor_in_place_t_Lambda_ref_ace58(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_7698a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor_in_place_t_Lambda_ref_141d9(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_5d775(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor_in_place_t_Lambda_ref_3b155(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_1a7de(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor_in_place_t_Lambda_ref_d3b25(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Lambda_ref_b25ae(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor_in_place_t_Lambda_ref_a80ac(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_632da(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_dtor_676ec(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_0b897(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_ea88f::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_345ee(this as *mut __Cr___optional_copy_assign_base_function_fn_0_ea88f, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_ea88f);
    }
}

impl __optional_move_assign_base_58b8 {
    #[inline]
    pub unsafe fn new_in_place_t_pair_JitPageReference_5d77_ref(
        p1: in_place_t,
        p2: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_6a71::new_in_place_t_pair_JitPageReference_5d77_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_91aac(this: *mut Self) {
        __optional_copy_assign_base_6a71::__Cr_dtor_0369d(this as *mut __optional_copy_assign_base_6a71);
    }
}

impl __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_WasmWrapperHandle_ref(
        p1: in_place_t,
        p2: shared_ptr<WasmWrapperHandle>,
    ) -> Self {
        Self { base: __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0::new_in_place_t_shared_ptr_WasmWrapperHandle_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eb648(this: *mut Self) {
        __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0::__Cr_dtor_2604e(
            this as *mut __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f0213(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>::__Cr_dtor_aa571(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5bcbf(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>::__Cr_dtor_ddfd7(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_90e41(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>::__Cr_dtor_3ffd1(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_e410e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_ParsedDateTime,
            __optional_move_base_unique_ptr_ParsedDateTime_0,
        >::__Cr_dtor_e8fa4(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_ParsedDateTime,
                __optional_move_base_unique_ptr_ParsedDateTime_0,
            >,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        unique_ptr_ParsedZonedDateTime,
        __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_a8beb(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_ParsedZonedDateTime,
            __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
        >::__Cr_dtor_2cd90(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_ParsedZonedDateTime,
                __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_559f3(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>::__Cr_dtor_8dbf7(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c4b9f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_PlainDateTime,
            __optional_move_base_unique_ptr_PlainDateTime_0,
        >::__Cr_dtor_3740f(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_PlainDateTime,
                __optional_move_base_unique_ptr_PlainDateTime_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_93752(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_PlainMonthDay,
            __optional_move_base_unique_ptr_PlainMonthDay_0,
        >::__Cr_dtor_9eee1(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_PlainMonthDay,
                __optional_move_base_unique_ptr_PlainMonthDay_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a0ad(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>::__Cr_dtor_c543e(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_4380e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_PlainYearMonth,
            __optional_move_base_unique_ptr_PlainYearMonth_0,
        >::__Cr_dtor_87ceb(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_PlainYearMonth,
                __optional_move_base_unique_ptr_PlainYearMonth_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b250f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>::__Cr_dtor_f0240(this as *mut __Cr___optional_copy_assign_base_bbc01<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e431f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            unique_ptr_ZonedDateTime,
            __optional_move_base_unique_ptr_ZonedDateTime_0,
        >::__Cr_dtor_b8055(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                unique_ptr_ZonedDateTime,
                __optional_move_base_unique_ptr_ZonedDateTime_0,
            >,
        );
    }
}

impl __optional_move_assign_base_weak_ptr_NativeModule_0 {
    #[inline]
    pub unsafe fn new_in_place_t_shared_ptr_NativeModule_ref(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_copy_assign_base_weak_ptr_NativeModule_0::new_in_place_t_shared_ptr_NativeModule_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06552(this: *mut Self) {
        __optional_copy_assign_base_weak_ptr_NativeModule_0::__Cr_dtor_a7851(
            this as *mut __optional_copy_assign_base_weak_ptr_NativeModule_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_weak_ptr_NativeModule_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_weak_ptr_NativeModule_0::ctor___optional_copy_assign_base_weak_ptr_NativeModule_0_ref(this as *mut __optional_copy_assign_base_weak_ptr_NativeModule_0, p1 as *mut __optional_copy_assign_base_weak_ptr_NativeModule_0);
    }
}

impl __Cr___optional_move_assign_base_a32dd<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0> {
    #[inline]
    pub unsafe fn new_in_place_t_OwnedRelativeTo_ref(p1: in_place_t, p2: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                temporal_rs_OwnedRelativeTo,
                __optional_move_base_OwnedRelativeTo_0,
            >::new_in_place_t_OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_33946(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::__Cr_dtor_29410(this as *mut __Cr___optional_copy_assign_base_bbc01<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<MicrotasksScope, __optional_move_base_MicrotasksScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_29b7f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::__Cr_dtor_47235(this as *mut __Cr___optional_copy_assign_base_bbc01<MicrotasksScope, __optional_move_base_MicrotasksScope_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<base_FunctionRef_fn_4e4b8, __Cr___optional_move_base_FunctionRef_fn_1_ff5f8>
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_42c06(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                base_FunctionRef_fn_4e4b8,
                __Cr___optional_move_base_FunctionRef_fn_1_ff5f8,
            >::__Cr_new_in_place_t_Lambda_ref_019ce(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<base_FunctionRef_fn_84929, __Cr___optional_move_base_FunctionRef_fn_1_d0d90>
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Lambda_ref_7284c(
        p1: in_place_t,
        p2: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                base_FunctionRef_fn_84929,
                __Cr___optional_move_base_FunctionRef_fn_1_d0d90,
            >::__Cr_new_in_place_t_Lambda_ref_84366(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_assign_base_MutexGuard_0 {
    #[inline]
    pub unsafe fn new_in_place_t_MutexGuard_ref(p1: in_place_t, p2: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __optional_copy_assign_base_MutexGuard_0::new_in_place_t_MutexGuard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_Mutex_ptr_ref(p1: in_place_t, p2: *mut Mutex) -> Self {
        Self {
            base: __optional_copy_assign_base_MutexGuard_0::new_in_place_t_Mutex_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_af29c(this: *mut Self) {
        __optional_copy_assign_base_MutexGuard_0::__Cr_dtor_f85a0(
            this as *mut __optional_copy_assign_base_MutexGuard_0,
        );
    }
}

impl __optional_move_assign_base_RecursiveMutexGuard_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6a4b1(this: *mut Self) {
        __optional_copy_assign_base_RecursiveMutexGuard_0::__Cr_dtor_5172f(
            this as *mut __optional_copy_assign_base_RecursiveMutexGuard_0,
        );
    }
}

impl __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0::ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
            this as *mut __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3cf9f(this: *mut Self) {
        __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0::__Cr_dtor_fbb3d(
            this as *mut __optional_copy_assign_base_SmallVector_ValueNode_ptr_8_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2b37a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>::__Cr_dtor_cc062(this as *mut __Cr___optional_copy_assign_base_bbc01<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da> {
    #[inline]
    pub unsafe fn __Cr_dtor_bbdc1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::__Cr_dtor_cf301(this as *mut __Cr___optional_copy_assign_base_bbc01<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf> {
    #[inline]
    pub unsafe fn __Cr_dtor_9aba6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>::__Cr_dtor_2bc51(this as *mut __Cr___optional_copy_assign_base_bbc01<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<AllocationCounter, __optional_move_base_AllocationCounter_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_32a00(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_dtor_763d8(this as *mut __Cr___optional_copy_assign_base_bbc01<AllocationCounter, __optional_move_base_AllocationCounter_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<AllowReindexScope, __optional_move_base_AllowReindexScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_9242e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_dtor_37a0d(this as *mut __Cr___optional_copy_assign_base_bbc01<AllowReindexScope, __optional_move_base_AllowReindexScope_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_58ddc(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            ClassScope_HeritageParsingScope,
            __optional_move_base_HeritageParsingScope_0,
        >::__Cr_dtor_83f1f(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                ClassScope_HeritageParsingScope,
                __optional_move_base_HeritageParsingScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<CompactionSpace, __optional_move_base_CompactionSpace_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_71c25(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CompactionSpace, __optional_move_base_CompactionSpace_0>::__Cr_dtor_9e7d7(this as *mut __Cr___optional_copy_assign_base_bbc01<CompactionSpace, __optional_move_base_CompactionSpace_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        DisableTemporaryObjectTracking,
        __optional_move_base_DisableTemporaryObjectTracking_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_d90f5(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            DisableTemporaryObjectTracking,
            __optional_move_base_DisableTemporaryObjectTracking_0,
        >::__Cr_dtor_46d44(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                DisableTemporaryObjectTracking,
                __optional_move_base_DisableTemporaryObjectTracking_0,
            >,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        DisallowJavascriptExecution,
        __optional_move_base_DisallowJavascriptExecution_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_6f170(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            DisallowJavascriptExecution,
            __optional_move_base_DisallowJavascriptExecution_0,
        >::__Cr_dtor_ca983(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                DisallowJavascriptExecution,
                __optional_move_base_DisallowJavascriptExecution_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013> {
    #[inline]
    pub unsafe fn __Cr_dtor_95878(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>::__Cr_dtor_f519e(this as *mut __Cr___optional_copy_assign_base_bbc01<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a5d62(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>::__Cr_dtor_68296(this as *mut __Cr___optional_copy_assign_base_bbc01<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>);
    }
}

impl __optional_move_assign_base_FastJsonStringifier_u16_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_92f28(this: *mut Self) {
        __optional_copy_assign_base_FastJsonStringifier_u16_0::__Cr_dtor_28474(
            this as *mut __optional_copy_assign_base_FastJsonStringifier_u16_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_fb23d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_dtor_27af3(this as *mut __Cr___optional_copy_assign_base_bbc01<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_221bb(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>::__Cr_dtor_08eb6(this as *mut __Cr___optional_copy_assign_base_bbc01<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d290e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_dtor_5af40(this as *mut __Cr___optional_copy_assign_base_bbc01<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_IsolateSafepointScope_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut IsolateSafepointScope,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::ctor_in_place_t_IsolateSafepointScope_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cd807(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_dtor_7171e(this as *mut __Cr___optional_copy_assign_base_bbc01<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bb164(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>::__Cr_dtor_8f3a9(this as *mut __Cr___optional_copy_assign_base_bbc01<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<MainAllocator, __optional_move_base_MainAllocator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_18e54(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_dd408(
            this as *mut __Cr___optional_copy_assign_base_bbc01<MainAllocator, __optional_move_base_MainAllocator_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<MarkingWorklists_Local, __optional_move_base_Local_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_40dd0(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_dtor_41e03(
            this as *mut __Cr___optional_copy_assign_base_bbc01<MarkingWorklists_Local, __optional_move_base_Local_0>,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        MemoryAllocator_MemoryChunkAllocationResult,
        __optional_move_base_MemoryChunkAllocationResult_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryChunkAllocationResult_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::ctor_in_place_t_MemoryChunkAllocationResult_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_97a6b(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_dtor_c7d45(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_MemoryChunkAllocationResult_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_MemoryChunkAllocationResult::__assign_from_92b6(
            this as *mut __optional_storage_base_MemoryChunkAllocationResult,
            __opt,
        );
        this
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>
{
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledVirtualMemory_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut MemoryPool_PooledVirtualMemory,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            MemoryPool_PooledVirtualMemory,
            __optional_move_base_PooledVirtualMemory_0,
        >::ctor_in_place_t_PooledVirtualMemory_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                MemoryPool_PooledVirtualMemory,
                __optional_move_base_PooledVirtualMemory_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_356a0(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            MemoryPool_PooledVirtualMemory,
            __optional_move_base_PooledVirtualMemory_0,
        >::__Cr_dtor_27a7d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                MemoryPool_PooledVirtualMemory,
                __optional_move_base_PooledVirtualMemory_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<OFStream, __optional_move_base_OFStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_33c13(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<OFStream, __optional_move_base_OFStream_0>::__Cr_dtor_15bbf(
            this as *mut __Cr___optional_copy_assign_base_bbc01<OFStream, __optional_move_base_OFStream_0>,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        OptionalTimedHistogramScope,
        __optional_move_base_OptionalTimedHistogramScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_9719c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            OptionalTimedHistogramScope,
            __optional_move_base_OptionalTimedHistogramScope_0,
        >::__Cr_dtor_563f0(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                OptionalTimedHistogramScope,
                __optional_move_base_OptionalTimedHistogramScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0998a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>::__Cr_dtor_cfc44(this as *mut __Cr___optional_copy_assign_base_bbc01<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<PooledPage, __optional_move_base_PooledPage_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_PooledPage_ref(this: *mut Self, p1: in_place_t, p2: *mut PooledPage) {
        __Cr___optional_copy_assign_base_bbc01::<PooledPage, __optional_move_base_PooledPage_0>::ctor_in_place_t_PooledPage_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<PooledPage, __optional_move_base_PooledPage_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5f742(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_dtor_202f6(
            this as *mut __Cr___optional_copy_assign_base_bbc01<PooledPage, __optional_move_base_PooledPage_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0> {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                RwxMemoryWriteScope,
                __optional_move_base_RwxMemoryWriteScope_0,
            >::new_in_place_t_i8_array_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0f97(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_dtor_13053(this as *mut __Cr___optional_copy_assign_base_bbc01<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<SafepointScope, __optional_move_base_SafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7d06a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SafepointScope, __optional_move_base_SafepointScope_0>::__Cr_dtor_6fba9(this as *mut __Cr___optional_copy_assign_base_bbc01<SafepointScope, __optional_move_base_SafepointScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3a91d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>::__Cr_dtor_401d9(this as *mut __Cr___optional_copy_assign_base_bbc01<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8> {
    #[inline]
    pub unsafe fn __Cr_dtor_5bb0f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>::__Cr_dtor_08dda(this as *mut __Cr___optional_copy_assign_base_bbc01<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<StdoutStream, __optional_move_base_StdoutStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ad40c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<StdoutStream, __optional_move_base_StdoutStream_0>::__Cr_dtor_c72ef(
            this as *mut __Cr___optional_copy_assign_base_bbc01<StdoutStream, __optional_move_base_StdoutStream_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<String__FlatContent, __optional_move_base_FlatContent_0> {
    #[inline]
    pub unsafe fn new_in_place_t_FlatContent_ref(p1: in_place_t, p2: *mut String__FlatContent) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<String__FlatContent, __optional_move_base_FlatContent_0>::new_in_place_t_FlatContent_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __Cr___optional_move_assign_base_a32dd<SuppressDebug, __optional_move_base_SuppressDebug_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_102fd(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SuppressDebug, __optional_move_base_SuppressDebug_0>::__Cr_dtor_ee4c7(
            this as *mut __Cr___optional_copy_assign_base_bbc01<SuppressDebug, __optional_move_base_SuppressDebug_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0> {
    #[inline]
    pub unsafe fn new_in_place_t_JitPageReference_ref(
        p1: in_place_t,
        p2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >::new_in_place_t_JitPageReference_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7eb1a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::__Cr_dtor_db88e(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_JitPageReference_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::ctor___optional_copy_assign_base_JitPageReference_0_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
            p1 as *mut __Cr___optional_copy_assign_base_bbc01<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_cd406(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>::__Cr_dtor_b2f48(this as *mut __Cr___optional_copy_assign_base_bbc01<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<UnparkedScope, __optional_move_base_UnparkedScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_90872(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_dtor_10b16(
            this as *mut __Cr___optional_copy_assign_base_bbc01<UnparkedScope, __optional_move_base_UnparkedScope_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<VirtualMemory, __optional_move_base_VirtualMemory_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_VirtualMemory_ref(this: *mut Self, p1: in_place_t, p2: *mut VirtualMemory) {
        __Cr___optional_copy_assign_base_bbc01::<VirtualMemory, __optional_move_base_VirtualMemory_0>::ctor_in_place_t_VirtualMemory_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<VirtualMemory, __optional_move_base_VirtualMemory_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_001d1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_dtor_a0f69(
            this as *mut __Cr___optional_copy_assign_base_bbc01<VirtualMemory, __optional_move_base_VirtualMemory_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_907d1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Zone, __optional_move_base_Zone_0>::__Cr_dtor_c2bff(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Zone, __optional_move_base_Zone_0>,
        );
    }
}

impl __optional_move_assign_base_ZoneMap_i32_i32_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_befe0(this: *mut Self) {
        __optional_copy_assign_base_ZoneMap_i32_i32_0::__Cr_dtor_c3395(
            this as *mut __optional_copy_assign_base_ZoneMap_i32_i32_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_ZoneMap_i32_i32_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_ZoneMap_i32_i32_0::ctor___optional_copy_assign_base_ZoneMap_i32_i32_0_ref(
            this as *mut __optional_copy_assign_base_ZoneMap_i32_i32_0,
            p1 as *mut __optional_copy_assign_base_ZoneMap_i32_i32_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_50a9d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>::__Cr_dtor_7a7ad(this as *mut __Cr___optional_copy_assign_base_bbc01<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        CodeAssemblerCompilationJob_TFDataAndPipeline,
        __optional_move_base_TFDataAndPipeline_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_31613(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            CodeAssemblerCompilationJob_TFDataAndPipeline,
            __optional_move_base_TFDataAndPipeline_0,
        >::__Cr_dtor_04bca(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                CodeAssemblerCompilationJob_TFDataAndPipeline,
                __optional_move_base_TFDataAndPipeline_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_ElementAccessInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut ElementAccessInfo) {
        __Cr___optional_copy_assign_base_bbc01::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::ctor_in_place_t_ElementAccessInfo_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>, p1, p2);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>
{
    #[inline]
    pub unsafe fn ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            PipelineCompilationJob_PipelineState,
            __optional_move_base_PipelineState_0,
        >::ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                PipelineCompilationJob_PipelineState,
                __optional_move_base_PipelineState_0,
            >,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0c9ca(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            PipelineCompilationJob_PipelineState,
            __optional_move_base_PipelineState_0,
        >::__Cr_dtor_30aa8(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                PipelineCompilationJob_PipelineState,
                __optional_move_base_PipelineState_0,
            >,
        );
    }
}

impl __optional_move_assign_base_385e {
    #[inline]
    pub unsafe fn __Cr_dtor_389e4(this: *mut Self) {
        __optional_copy_assign_base_0902::__Cr_dtor_3a3b9(this as *mut __optional_copy_assign_base_0902);
    }
}

impl __optional_move_assign_base_5b5e {
    #[inline]
    pub unsafe fn __Cr_dtor_93cde(this: *mut Self) {
        __optional_copy_assign_base_8362::__Cr_dtor_b9c1b(this as *mut __optional_copy_assign_base_8362);
    }
}

impl __optional_move_assign_base_a11d {
    #[inline]
    pub unsafe fn __Cr_dtor_daabe(this: *mut Self) {
        __optional_copy_assign_base_fb7c::__Cr_dtor_05961(this as *mut __optional_copy_assign_base_fb7c);
    }
}

impl __optional_move_assign_base_b595 {
    #[inline]
    pub unsafe fn __Cr_dtor_11029(this: *mut Self) {
        __optional_copy_assign_base_673a::__Cr_dtor_f0754(this as *mut __optional_copy_assign_base_673a);
    }
}

impl __optional_move_assign_base_dffe {
    #[inline]
    pub unsafe fn __Cr_dtor_2e6c5(this: *mut Self) {
        __optional_copy_assign_base_7d9c::__Cr_dtor_53eac(this as *mut __optional_copy_assign_base_7d9c);
    }
}

impl __optional_move_assign_base_5abe {
    #[inline]
    pub unsafe fn __Cr_dtor_d14f4(this: *mut Self) {
        __optional_copy_assign_base_d2be::__Cr_dtor_f7f08(this as *mut __optional_copy_assign_base_d2be);
    }
}

impl __optional_move_assign_base_90cb {
    #[inline]
    pub unsafe fn __Cr_dtor_026f1(this: *mut Self) {
        __optional_copy_assign_base_9f22::__Cr_dtor_c53ba(this as *mut __optional_copy_assign_base_9f22);
    }
}

impl __optional_move_assign_base_97ad {
    #[inline]
    pub unsafe fn __Cr_dtor_7c1fa(this: *mut Self) {
        __optional_copy_assign_base_7bdd::__Cr_dtor_28f79(this as *mut __optional_copy_assign_base_7bdd);
    }
}

impl __optional_move_assign_base_4ad8 {
    #[inline]
    pub unsafe fn __Cr_dtor_c05fa(this: *mut Self) {
        __optional_copy_assign_base_368c::__Cr_dtor_68ba6(this as *mut __optional_copy_assign_base_368c);
    }
}

impl __optional_move_assign_base_0c33 {
    #[inline]
    pub unsafe fn __Cr_dtor_5fbce(this: *mut Self) {
        __optional_copy_assign_base_3f60::__Cr_dtor_9b5ca(this as *mut __optional_copy_assign_base_3f60);
    }
}

impl __optional_move_assign_base_cff1 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d74e(this: *mut Self) {
        __optional_copy_assign_base_ee70::__Cr_dtor_d9f28(this as *mut __optional_copy_assign_base_ee70);
    }
}

impl __optional_move_assign_base_71b1 {
    #[inline]
    pub unsafe fn __Cr_dtor_441a7(this: *mut Self) {
        __optional_copy_assign_base_da4a::__Cr_dtor_2d820(this as *mut __optional_copy_assign_base_da4a);
    }
}

impl __optional_move_assign_base_e7c2 {
    #[inline]
    pub unsafe fn __Cr_dtor_c440b(this: *mut Self) {
        __optional_copy_assign_base_c9cd::__Cr_dtor_9b99b(this as *mut __optional_copy_assign_base_c9cd);
    }
}

impl __optional_move_assign_base_44bd {
    #[inline]
    pub unsafe fn __Cr_dtor_41ad2(this: *mut Self) {
        __optional_copy_assign_base_f2e3::__Cr_dtor_32ba7(this as *mut __optional_copy_assign_base_f2e3);
    }
}

impl __optional_move_assign_base_6594 {
    #[inline]
    pub unsafe fn __Cr_dtor_12110(this: *mut Self) {
        __optional_copy_assign_base_ff29::__Cr_dtor_b50b2(this as *mut __optional_copy_assign_base_ff29);
    }
}

impl __optional_move_assign_base_41a5 {
    #[inline]
    pub unsafe fn __Cr_dtor_df042(this: *mut Self) {
        __optional_copy_assign_base_3c78::__Cr_dtor_988b7(this as *mut __optional_copy_assign_base_3c78);
    }
}

impl __optional_move_assign_base_fc4e {
    #[inline]
    pub unsafe fn __Cr_dtor_911a4(this: *mut Self) {
        __optional_copy_assign_base_fd6b::__Cr_dtor_905f6(this as *mut __optional_copy_assign_base_fd6b);
    }
}

impl __optional_move_assign_base_ae87 {
    #[inline]
    pub unsafe fn __Cr_dtor_96481(this: *mut Self) {
        __optional_copy_assign_base_f4d9::__Cr_dtor_2f708(this as *mut __optional_copy_assign_base_f4d9);
    }
}

impl __optional_move_assign_base_f786 {
    #[inline]
    pub unsafe fn __Cr_dtor_587d2(this: *mut Self) {
        __optional_copy_assign_base_5d77::__Cr_dtor_86244(this as *mut __optional_copy_assign_base_5d77);
    }
}

impl __optional_move_assign_base_d0f6 {
    #[inline]
    pub unsafe fn __Cr_dtor_95f36(this: *mut Self) {
        __optional_copy_assign_base_7650::__Cr_dtor_af32b(this as *mut __optional_copy_assign_base_7650);
    }
}

impl __optional_move_assign_base_cff2 {
    #[inline]
    pub unsafe fn __Cr_dtor_3a145(this: *mut Self) {
        __optional_copy_assign_base_829c::__Cr_dtor_19469(this as *mut __optional_copy_assign_base_829c);
    }
}

impl __optional_move_assign_base_0bb8 {
    #[inline]
    pub unsafe fn __Cr_dtor_e96fa(this: *mut Self) {
        __optional_copy_assign_base_7f76::__Cr_dtor_17e36(this as *mut __optional_copy_assign_base_7f76);
    }
}

impl __optional_move_assign_base_a287 {
    #[inline]
    pub unsafe fn __Cr_dtor_6ce0f(this: *mut Self) {
        __optional_copy_assign_base_18b4::__Cr_dtor_142cc(this as *mut __optional_copy_assign_base_18b4);
    }
}

impl __optional_move_assign_base_8185 {
    #[inline]
    pub unsafe fn __Cr_dtor_2fd2e(this: *mut Self) {
        __optional_copy_assign_base_3f5a::__Cr_dtor_da7e4(this as *mut __optional_copy_assign_base_3f5a);
    }
}

impl __optional_move_assign_base_6f36 {
    #[inline]
    pub unsafe fn __Cr_dtor_b2a63(this: *mut Self) {
        __optional_copy_assign_base_6700::__Cr_dtor_15277(this as *mut __optional_copy_assign_base_6700);
    }
}

impl __optional_move_assign_base_688e {
    #[inline]
    pub unsafe fn __Cr_dtor_ba579(this: *mut Self) {
        __optional_copy_assign_base_31e3::__Cr_dtor_6270a(this as *mut __optional_copy_assign_base_31e3);
    }
}

impl __optional_move_assign_base_36e7 {
    #[inline]
    pub unsafe fn __Cr_dtor_cc5f4(this: *mut Self) {
        __optional_copy_assign_base_c3c9::__Cr_dtor_48949(this as *mut __optional_copy_assign_base_c3c9);
    }
}

impl __Cr___optional_move_assign_base_a32dd<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc815(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_dtor_c9d43(this as *mut __Cr___optional_copy_assign_base_bbc01<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<PipelineData, __optional_move_base_PipelineData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a61d2(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<PipelineData, __optional_move_base_PipelineData_0>::__Cr_dtor_75b50(
            this as *mut __Cr___optional_copy_assign_base_bbc01<PipelineData, __optional_move_base_PipelineData_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<CodegenComponent, __optional_move_base_CodegenComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_6e4be(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CodegenComponent, __optional_move_base_CodegenComponent_0>::__Cr_dtor_431a7(this as *mut __Cr___optional_copy_assign_base_bbc01<CodegenComponent, __optional_move_base_CodegenComponent_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<GraphComponent, __optional_move_base_GraphComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_917cb(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<GraphComponent, __optional_move_base_GraphComponent_0>::__Cr_dtor_8e385(this as *mut __Cr___optional_copy_assign_base_bbc01<GraphComponent, __optional_move_base_GraphComponent_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<InstructionComponent, __optional_move_base_InstructionComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_304ad(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<InstructionComponent, __optional_move_base_InstructionComponent_0>::__Cr_dtor_5e781(this as *mut __Cr___optional_copy_assign_base_bbc01<InstructionComponent, __optional_move_base_InstructionComponent_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<RegisterComponent, __optional_move_base_RegisterComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dc7c3(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<RegisterComponent, __optional_move_base_RegisterComponent_0>::__Cr_dtor_f31a7(this as *mut __Cr___optional_copy_assign_base_bbc01<RegisterComponent, __optional_move_base_RegisterComponent_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_469fe(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::__Cr_dtor_0731b(this as *mut __Cr___optional_copy_assign_base_bbc01<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7436e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::__Cr_dtor_2ea2d(this as *mut __Cr___optional_copy_assign_base_bbc01<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        BytecodeGenerator_HoleCheckElisionScope,
        __optional_move_base_HoleCheckElisionScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_47c6b(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            BytecodeGenerator_HoleCheckElisionScope,
            __optional_move_base_HoleCheckElisionScope_0,
        >::__Cr_dtor_52f3b(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                BytecodeGenerator_HoleCheckElisionScope,
                __optional_move_base_HoleCheckElisionScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<BasicBlockRef, __optional_move_base_BasicBlockRef_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_BasicBlockRef_ptr_ref(this: *mut Self, p1: in_place_t, p2: *mut BasicBlockRef) {
        __Cr___optional_copy_assign_base_bbc01::<BasicBlockRef, __optional_move_base_BasicBlockRef_0>::ctor_in_place_t_BasicBlockRef_ptr_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<BasicBlockRef, __optional_move_base_BasicBlockRef_0>, p1, p2);
    }
}

impl __Cr___optional_move_assign_base_a32dd<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8fb6d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            MaglevGraphLabellerScope,
            __optional_move_base_MaglevGraphLabellerScope_0,
        >::__Cr_dtor_d7d91(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                MaglevGraphLabellerScope,
                __optional_move_base_MaglevGraphLabellerScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_LoopInfo_ref(this: *mut Self, p1: in_place_t, p2: *mut MaglevLoopPeeler_LoopInfo) {
        __Cr___optional_copy_assign_base_bbc01::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::ctor_in_place_t_LoopInfo_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a75c3(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_dtor_73d23(this as *mut __Cr___optional_copy_assign_base_bbc01<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>);
    }
}

impl __optional_move_assign_base_Label_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a2132(this: *mut Self) {
        __optional_copy_assign_base_Label_0::__Cr_dtor_51a34(this as *mut __optional_copy_assign_base_Label_0);
    }
}

impl __Cr___optional_move_assign_base_a32dd<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b982c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>::__Cr_dtor_0791e(this as *mut __Cr___optional_copy_assign_base_bbc01<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_7fff1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            LiftoffCompiler_TraceFunctionExit,
            __optional_move_base_TraceFunctionExit_0,
        >::__Cr_dtor_a33a3(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                LiftoffCompiler_TraceFunctionExit,
                __optional_move_base_TraceFunctionExit_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<CompilationEnv, __optional_move_base_CompilationEnv_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_278f6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_dtor_81882(this as *mut __Cr___optional_copy_assign_base_bbc01<CompilationEnv, __optional_move_base_CompilationEnv_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        BodyGen_GeneratorRecursionScope,
        __optional_move_base_GeneratorRecursionScope_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_514be(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            BodyGen_GeneratorRecursionScope,
            __optional_move_base_GeneratorRecursionScope_0,
        >::__Cr_dtor_7affd(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                BodyGen_GeneratorRecursionScope,
                __optional_move_base_GeneratorRecursionScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_7c230(this: *mut Self, p1: in_place_t, p2: *const String16) {
        __Cr___optional_copy_assign_base_bbc01::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_ab3c9(this as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_6dea0(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __Cr___optional_copy_assign_base_bbc01::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_2f4e2(this as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_String16_ref_1163d(this: *mut Self, p1: in_place_t, p2: *mut String16) {
        __Cr___optional_copy_assign_base_bbc01::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_91421(this as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7b940(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<String16, __optional_move_base_String16_0>::__Cr_dtor_d148d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_String16_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<String16, __optional_move_base_String16_0>::ctor___optional_copy_assign_base_String16_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<String16, __optional_move_base_String16_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<Binary, __optional_move_base_Binary_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a9f26(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Binary, __optional_move_base_Binary_0>::__Cr_dtor_b6a33(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Binary, __optional_move_base_Binary_0>,
        );
    }
}

impl __optional_move_assign_base_WriteBarrierPromise_0 {
    #[inline]
    pub unsafe fn __Cr_new_8b19d() -> Self {
        Self {
            base: __optional_copy_assign_base_WriteBarrierPromise_0::__Cr_new_22444(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_606a6(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_string_0::__Cr_ctor___optional_copy_assign_base_string_0_ref_bc97b(
            this as *mut __optional_copy_assign_base_string_0,
            p1 as *mut __optional_copy_assign_base_string_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e> {
    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_6b0c_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>::ctor___optional_copy_assign_base_b780_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>);
    }
}

impl __Cr___optional_move_assign_base_PendingSplice_0_255c0 {
    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_PendingSplice_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b::ctor___optional_copy_assign_base_PendingSplice_0_ref(
            this as *mut __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b,
            p1 as *mut __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b,
        );
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_PendingSplice_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __Cr___optional_storage_base_PendingSplice_a3966::__assign_from_b81a(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl __Cr_optional_695cf<StackStartScope, __optional_move_base_StackStartScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b3bc1(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<StackStartScope, __optional_move_base_StackStartScope_0>::__Cr_dtor_06ca4(this as *mut __Cr___optional_move_assign_base_a32dd<StackStartScope, __optional_move_base_StackStartScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_StackSlot_ref_0(this: *mut Self, __args: *mut Stack_StackSlot) -> *mut StackStartScope {
        __Cr___optional_destruct_base_85709::<StackStartScope>::__Cr_reset_44780(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_StackStartScope::__construct_StackSlot_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_StackStartScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>,
    ) {
        __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_dtor_7bec5(
            this,
        )
    }
}

impl __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7bec5(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_dtor_de6a9(this as *mut __Cr___optional_move_assign_base_a32dd<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>);
    }

    #[inline]
    pub unsafe fn ctor_SweptPageState_0(this: *mut Self, __v: *mut SweepingState_SweptPageState) {
        __Cr___optional_move_assign_base_a32dd::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::ctor_in_place_t_SweptPageState_ref(this as *mut __Cr___optional_move_assign_base_a32dd<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>, in_place, __v);
    }
}

impl __Cr_optional_695cf<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_6b7e4(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            CheckedAllocationSampler,
            __optional_move_base_CheckedAllocationSampler_0,
        >::__Cr_dtor_833e4(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                CheckedAllocationSampler,
                __optional_move_base_CheckedAllocationSampler_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn new_in_place_t_3a48(p1: in_place_t, __args: *mut HeapBase, __args_3: *mut AllocationSampler) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                CheckedAllocationSampler,
                __optional_move_base_CheckedAllocationSampler_0,
            >::new_in_place_t_HeapBase_ref_AllocationSampler_ref(in_place, __args, __args_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for optional_InternalScope_0_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_InternalScope_0_0) { optional_InternalScope_0_0::__Cr_dtor_6df1a(this) }
}

impl optional_InternalScope_0_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6df1a(this: *mut Self) {
        __optional_move_assign_base_InternalScope_0_0_0::__Cr_dtor_334d2(
            this as *mut __optional_move_assign_base_InternalScope_0_0_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_StatsCollector_ptr_ref_ScopeId_0(
        this: *mut Self,
        __args: *const *mut StatsCollector,
        __args_2: *mut StatsCollector_ScopeId,
    ) -> *mut StatsCollector_InternalScope<0, 0> {
        __optional_destruct_base_InternalScope_0_0_0::__Cr_reset_37bbb(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_InternalScope_0_0::__construct_StatsCollector_ptr_ref_ScopeId(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_InternalScope_0_0::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0>) {
        __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_dtor_e54df(this)
    }
}

impl __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e54df(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_dtor_168ce(
            this as *mut __Cr___optional_move_assign_base_a32dd<UnicodeString, __optional_move_base_UnicodeString_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_UnicodeString_0(this: *mut Self, __v: *mut UnicodeString) {
        __Cr___optional_move_assign_base_a32dd::<UnicodeString, __optional_move_base_UnicodeString_0>::ctor_in_place_t_UnicodeString_ref(this as *mut __Cr___optional_move_assign_base_a32dd<UnicodeString, __optional_move_base_UnicodeString_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_value_7decd(this: *mut Self) -> *mut UnicodeString {
        if !__optional_storage_base_UnicodeString::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_UnicodeString,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_UnicodeString::__Cr___get_724cd(this as *mut __optional_storage_base_UnicodeString)
    }
}

impl rt::Destroy for __Cr_optional_695cf<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>,
    ) {
        __Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_dtor_31487(
            this,
        )
    }
}

impl __Cr_optional_695cf<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c> {
    #[inline]
    pub unsafe fn __Cr_dtor_31487(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_dtor_21557(this as *mut __Cr___optional_move_assign_base_a32dd<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_50c20(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_a32dd::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_abf50(this as *mut __Cr___optional_move_assign_base_a32dd<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>, p1 as *const __Cr___optional_move_assign_base_a32dd<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_ref_0(this: *mut Self, __v: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda) {
        __Cr___optional_move_assign_base_a32dd::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_ctor_in_place_t_Lambda_ref_02bd7(this as *mut __Cr___optional_move_assign_base_a32dd<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_function_fn_e5b47 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_function_fn_e5b47) {
        __Cr_optional_function_fn_e5b47::__Cr_dtor_f8e47(this)
    }
}

impl __Cr_optional_function_fn_e5b47 {
    #[inline]
    pub unsafe fn __Cr_dtor_f8e47(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_dtor_632da(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_b60c3(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_0b897(this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a, p1 as *const __Cr___optional_move_assign_base_function_fn_0_5090a);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_389_fa6bc(
        this: *mut Self,
        __v: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor_in_place_t_Lambda_ref_1a7de(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_389_5bb82(
        this: *mut Self,
        __v: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor_in_place_t_Lambda_ref_a32e7(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_389_2e62a(
        this: *mut Self,
        __v: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor_in_place_t_Lambda_ref_7698a(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_389_da5a4(
        this: *mut Self,
        __v: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor_in_place_t_Lambda_ref_5d775(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_389_55f60(
        this: *mut Self,
        __v: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __Cr___optional_move_assign_base_function_fn_0_5090a::__Cr_ctor_in_place_t_Lambda_ref_b25ae(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_5090a,
            in_place,
            __v,
        );
    }
}

impl optional_43c3 {
    #[inline]
    pub unsafe fn __Cr_dtor_fff7e(this: *mut Self) {
        __optional_move_assign_base_58b8::__Cr_dtor_91aac(this as *mut __optional_move_assign_base_58b8);
    }

    #[inline]
    pub unsafe fn new_e226(__v: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>) -> Self {
        Self {
            base: __optional_move_assign_base_58b8::new_in_place_t_pair_JitPageReference_5d77_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for optional_shared_ptr_WasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_shared_ptr_WasmWrapperHandle) {
        optional_shared_ptr_WasmWrapperHandle::__Cr_dtor_5de90(this)
    }
}

impl optional_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn __Cr_dtor_5de90(this: *mut Self) {
        __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0::__Cr_dtor_eb648(
            this as *mut __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0,
        );
    }

    #[inline]
    pub unsafe fn new_798f(__v: shared_ptr<WasmWrapperHandle>) -> Self {
        Self { base: __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0::new_in_place_t_shared_ptr_WasmWrapperHandle_ref(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>) {
        __Cr_optional_695cf::<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>::__Cr_dtor_01cff(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_01cff(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>::__Cr_dtor_f0213(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_Duration, __optional_move_base_unique_ptr_Duration_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>) {
        __Cr_optional_695cf::<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>::__Cr_dtor_15a51(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_15a51(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>::__Cr_dtor_5bcbf(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_Instant, __optional_move_base_unique_ptr_Instant_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>::__Cr_dtor_b9813(
            this,
        )
    }
}

impl __Cr_optional_695cf<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b9813(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>::__Cr_dtor_90e41(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_ParsedDate, __optional_move_base_unique_ptr_ParsedDate_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0>::__Cr_dtor_bee3b(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_ParsedDateTime, __optional_move_base_unique_ptr_ParsedDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bee3b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_ParsedDateTime,
            __optional_move_base_unique_ptr_ParsedDateTime_0,
        >::__Cr_dtor_e410e(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_ParsedDateTime,
                __optional_move_base_unique_ptr_ParsedDateTime_0,
            >,
        );
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<unique_ptr_ParsedZonedDateTime, __optional_move_base_unique_ptr_ParsedZonedDateTime_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            unique_ptr_ParsedZonedDateTime,
            __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
        >,
    ) {
        __Cr_optional_695cf::<unique_ptr_ParsedZonedDateTime, __optional_move_base_unique_ptr_ParsedZonedDateTime_0>::__Cr_dtor_baefa(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_ParsedZonedDateTime, __optional_move_base_unique_ptr_ParsedZonedDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_baefa(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_ParsedZonedDateTime,
            __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
        >::__Cr_dtor_a8beb(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_ParsedZonedDateTime,
                __optional_move_base_unique_ptr_ParsedZonedDateTime_0,
            >,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>::__Cr_dtor_c4d84(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c4d84(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>::__Cr_dtor_559f3(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainDate, __optional_move_base_unique_ptr_PlainDate_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0>::__Cr_dtor_bfd22(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_PlainDateTime, __optional_move_base_unique_ptr_PlainDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bfd22(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_PlainDateTime,
            __optional_move_base_unique_ptr_PlainDateTime_0,
        >::__Cr_dtor_c4b9f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_PlainDateTime,
                __optional_move_base_unique_ptr_PlainDateTime_0,
            >,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0>::__Cr_dtor_f2f20(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_PlainMonthDay, __optional_move_base_unique_ptr_PlainMonthDay_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f2f20(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_PlainMonthDay,
            __optional_move_base_unique_ptr_PlainMonthDay_0,
        >::__Cr_dtor_93752(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_PlainMonthDay,
                __optional_move_base_unique_ptr_PlainMonthDay_0,
            >,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>::__Cr_dtor_dc101(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dc101(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>::__Cr_dtor_9a0ad(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_PlainTime, __optional_move_base_unique_ptr_PlainTime_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0>::__Cr_dtor_58216(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_PlainYearMonth, __optional_move_base_unique_ptr_PlainYearMonth_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_58216(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_PlainYearMonth,
            __optional_move_base_unique_ptr_PlainYearMonth_0,
        >::__Cr_dtor_4380e(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_PlainYearMonth,
                __optional_move_base_unique_ptr_PlainYearMonth_0,
            >,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>) {
        __Cr_optional_695cf::<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>::__Cr_dtor_88c38(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_88c38(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>::__Cr_dtor_b250f(this as *mut __Cr___optional_move_assign_base_a32dd<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0>,
    ) {
        __Cr_optional_695cf::<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0>::__Cr_dtor_3fe55(this)
    }
}

impl __Cr_optional_695cf<unique_ptr_ZonedDateTime, __optional_move_base_unique_ptr_ZonedDateTime_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3fe55(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            unique_ptr_ZonedDateTime,
            __optional_move_base_unique_ptr_ZonedDateTime_0,
        >::__Cr_dtor_e431f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                unique_ptr_ZonedDateTime,
                __optional_move_base_unique_ptr_ZonedDateTime_0,
            >,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_f64, __optional_move_base_vector_f64_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_f64, __optional_move_base_vector_f64_0>) {
        __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_f32, __optional_move_base_vector_f32_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_f32, __optional_move_base_vector_f32_0>) {
        __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0>) {
        __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>,
    ) {
        __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_dtor_baffd(
            this,
        )
    }
}

impl rt::Destroy for optional_weak_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_weak_ptr_NativeModule) {
        optional_weak_ptr_NativeModule::__Cr_dtor_fc49d(this)
    }
}

impl optional_weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_dtor_fc49d(this: *mut Self) {
        __optional_move_assign_base_weak_ptr_NativeModule_0::__Cr_dtor_06552(
            this as *mut __optional_move_assign_base_weak_ptr_NativeModule_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_weak_ptr_NativeModule_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_weak_ptr_NativeModule_0::ctor___optional_move_assign_base_weak_ptr_NativeModule_0_ref(this as *mut __optional_move_assign_base_weak_ptr_NativeModule_0, p1 as *mut __optional_move_assign_base_weak_ptr_NativeModule_0);
    }

    #[inline]
    pub unsafe fn new_shared_ptr_NativeModule_ref_0(__v: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_move_assign_base_weak_ptr_NativeModule_0::new_in_place_t_shared_ptr_NativeModule_ref(
                in_place, __v,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>,
    ) {
        __Cr_optional_695cf::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::__Cr_dtor_18981(
            this,
        )
    }
}

impl __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_18981(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::__Cr_dtor_33946(this as *mut __Cr___optional_move_assign_base_a32dd<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>);
    }

    #[inline]
    pub unsafe fn new_OwnedRelativeTo_0(__v: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                temporal_rs_OwnedRelativeTo,
                __optional_move_base_OwnedRelativeTo_0,
            >::new_in_place_t_OwnedRelativeTo_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<MicrotasksScope, __optional_move_base_MicrotasksScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<MicrotasksScope, __optional_move_base_MicrotasksScope_0>) {
        __Cr_optional_695cf::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::__Cr_dtor_befb8(this)
    }
}

impl __Cr_optional_695cf<MicrotasksScope, __optional_move_base_MicrotasksScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_befb8(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::__Cr_dtor_29b7f(this as *mut __Cr___optional_move_assign_base_a32dd<MicrotasksScope, __optional_move_base_MicrotasksScope_0>);
    }
}

impl rt::Destroy for optional_MutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_MutexGuard) { optional_MutexGuard::__Cr_dtor_02cad(this) }
}

impl optional_MutexGuard {
    #[inline]
    pub unsafe fn __Cr_dtor_02cad(this: *mut Self) {
        __optional_move_assign_base_MutexGuard_0::__Cr_dtor_af29c(
            this as *mut __optional_move_assign_base_MutexGuard_0,
        );
    }

    #[inline]
    pub unsafe fn new_MutexGuard_0(__v: *mut LockGuard<Mutex>) -> Self {
        Self {
            base: __optional_move_assign_base_MutexGuard_0::new_in_place_t_MutexGuard_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_Mutex_ptr_0(__v: *mut Mutex) -> Self {
        Self {
            base: __optional_move_assign_base_MutexGuard_0::new_in_place_t_Mutex_ptr_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_Mutex_ref_0(this: *mut Self, __args: *mut Mutex) -> *mut LockGuard<Mutex> {
        __Cr___optional_destruct_base_85709::<LockGuard<Mutex>>::__Cr_reset_20083(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_MutexGuard::__construct_Mutex_ref(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_MutexGuard::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_RecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_RecursiveMutexGuard) { optional_RecursiveMutexGuard::__Cr_dtor_4ed16(this) }
}

impl optional_RecursiveMutexGuard {
    #[inline]
    pub unsafe fn __Cr_dtor_4ed16(this: *mut Self) {
        __optional_move_assign_base_RecursiveMutexGuard_0::__Cr_dtor_6a4b1(
            this as *mut __optional_move_assign_base_RecursiveMutexGuard_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_RecursiveMutex_ptr_0(
        this: *mut Self,
        __args: *mut *mut RecursiveMutex,
    ) -> *mut LockGuard<RecursiveMutex> {
        __Cr___optional_destruct_base_85709::<LockGuard<RecursiveMutex>>::__Cr_reset_6ca93(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_RecursiveMutexGuard::__construct_RecursiveMutex_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_RecursiveMutexGuard::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_SmallVector_ValueNode_ptr_8) {
        optional_SmallVector_ValueNode_ptr_8::__Cr_dtor_63e92(this)
    }
}

impl optional_SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn __Cr_dtor_63e92(this: *mut Self) {
        __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0::__Cr_dtor_3cf9f(
            this as *mut __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_SmallVector_ValueNode_ptr_8_0(
        this: *mut Self,
        __v: *mut base_SmallVector_fb147<*mut ValueNode, 8>,
    ) {
        __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0::ctor_in_place_t_SmallVector_ValueNode_ptr_8_ref(
            this as *mut __optional_move_assign_base_SmallVector_ValueNode_ptr_8_0,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>,
    ) {
        __Cr_optional_695cf::<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>::__Cr_dtor_443cc(this)
    }
}

impl __Cr_optional_695cf<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_443cc(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>::__Cr_dtor_2b37a(this as *mut __Cr___optional_move_assign_base_a32dd<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_aa436(
        this: *mut Self,
        __args: *mut *mut crate::include::v8_isolate::Isolate,
    ) -> *mut SideEffectCheckScope {
        __Cr___optional_destruct_base_85709::<SideEffectCheckScope>::__Cr_reset_6eccb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_SideEffectCheckScope::__Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_fef40(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_SideEffectCheckScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>,
    ) {
        __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::__Cr_dtor_66d67(
            this,
        )
    }
}

impl __Cr_optional_695cf<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da> {
    #[inline]
    pub unsafe fn __Cr_dtor_66d67(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::__Cr_dtor_bbdc1(this as *mut __Cr___optional_move_assign_base_a32dd<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>);
    }

    #[inline]
    pub unsafe fn emplace_Isolate_ref_0(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut SweepingOnMutatorThreadForGlobalHandlesScope {
        __Cr___optional_destruct_base_85709::<SweepingOnMutatorThreadForGlobalHandlesScope>::__Cr_reset_f323b(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_258e::__construct_Isolate_ref(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_258e::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>) {
        __Cr_optional_695cf::<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>::__Cr_dtor_941e0(this)
    }
}

impl __Cr_optional_695cf<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf> {
    #[inline]
    pub unsafe fn __Cr_dtor_941e0(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>::__Cr_dtor_9aba6(this as *mut __Cr___optional_move_assign_base_a32dd<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>);
    }

    #[inline]
    pub unsafe fn emplace_TracedHandles_ref_0(
        this: *mut Self,
        __args: *mut TracedHandles,
    ) -> *mut WeakProcessingForGlobalHandlesScope {
        __Cr___optional_destruct_base_85709::<WeakProcessingForGlobalHandlesScope>::__Cr_reset_20eda(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ae9d::__construct_TracedHandles_ref(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_ae9d::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<AllocationCounter, __optional_move_base_AllocationCounter_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_98bc0(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_dtor_32a00(this as *mut __Cr___optional_move_assign_base_a32dd<AllocationCounter, __optional_move_base_AllocationCounter_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_0d734(this: *mut Self) -> *mut AllocationCounter {
        __Cr___optional_destruct_base_85709::<AllocationCounter>::__Cr_reset_e7819(
            this as *mut __Cr___optional_destruct_base_85709<AllocationCounter>,
        );
        __optional_storage_base_AllocationCounter::__Cr___construct_163_2c4c7(
            this as *mut __optional_storage_base_AllocationCounter,
        );
        __optional_storage_base_AllocationCounter::__Cr___get_724cd(
            this as *mut __optional_storage_base_AllocationCounter,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_const_742f3(this: *const Self) -> *const AllocationCounter {
        if !__optional_storage_base_AllocationCounter::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_AllocationCounter,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_AllocationCounter::__Cr___get_const_24041(
            this as *const __optional_storage_base_AllocationCounter,
        )
    }
}

impl __Cr_optional_695cf<AllowReindexScope, __optional_move_base_AllowReindexScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c839f(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_dtor_9242e(this as *mut __Cr___optional_move_assign_base_a32dd<AllowReindexScope, __optional_move_base_AllowReindexScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_i32_ptr_0(this: *mut Self, __args: *mut *mut i32) -> *mut AllowReindexScope {
        __Cr___optional_destruct_base_85709::<AllowReindexScope>::__Cr_reset_81d03(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_AllowReindexScope::__construct_i32_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_AllowReindexScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>,
    ) {
        __Cr_optional_695cf::<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>::__Cr_dtor_61483(this)
    }
}

impl __Cr_optional_695cf<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_61483(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            ClassScope_HeritageParsingScope,
            __optional_move_base_HeritageParsingScope_0,
        >::__Cr_dtor_58ddc(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                ClassScope_HeritageParsingScope,
                __optional_move_base_HeritageParsingScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_ClassScope_ptr_0(
        this: *mut Self,
        __args: *mut *mut ClassScope,
    ) -> *mut ClassScope_HeritageParsingScope {
        __Cr___optional_destruct_base_85709::<ClassScope_HeritageParsingScope>::__Cr_reset_0bd66(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_HeritageParsingScope::__construct_ClassScope_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_HeritageParsingScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<CompactionSpace, __optional_move_base_CompactionSpace_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_64a65(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CompactionSpace, __optional_move_base_CompactionSpace_0>::__Cr_dtor_71c25(this as *mut __Cr___optional_move_assign_base_a32dd<CompactionSpace, __optional_move_base_CompactionSpace_0>);
    }

    #[inline]
    pub unsafe fn emplace_Heap_ptr_7081(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *mut AllocationSpace,
        __args_3: *mut Executability,
        __args_4: *mut CompactionSpaceKind,
        __args_5: *const CompactionSpace_DestinationHeap,
    ) -> *mut CompactionSpace {
        __Cr___optional_destruct_base_85709::<CompactionSpace>::__Cr_reset_641b4(
            this as *mut __Cr___optional_destruct_base_85709<CompactionSpace>,
        );
        __optional_storage_base_CompactionSpace::__construct_Heap_ptr_cf59(
            this as *mut __optional_storage_base_CompactionSpace,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
        );
        __optional_storage_base_CompactionSpace::__Cr___get_724cd(this as *mut __optional_storage_base_CompactionSpace)
    }
}

impl rt::Destroy for __Cr_optional_695cf<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>) {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_dtor_c5995(this)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<DisableTemporaryObjectTracking, __optional_move_base_DisableTemporaryObjectTracking_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            DisableTemporaryObjectTracking,
            __optional_move_base_DisableTemporaryObjectTracking_0,
        >,
    ) {
        __Cr_optional_695cf::<DisableTemporaryObjectTracking, __optional_move_base_DisableTemporaryObjectTracking_0>::__Cr_dtor_8ecd6(this)
    }
}

impl __Cr_optional_695cf<DisableTemporaryObjectTracking, __optional_move_base_DisableTemporaryObjectTracking_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8ecd6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            DisableTemporaryObjectTracking,
            __optional_move_base_DisableTemporaryObjectTracking_0,
        >::__Cr_dtor_d90f5(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DisableTemporaryObjectTracking,
                __optional_move_base_DisableTemporaryObjectTracking_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Debug_ptr_0_Debug_ptr_ref_467_fb9ee(
        this: *mut Self,
        __args: *mut *mut Debug,
    ) -> *mut DisableTemporaryObjectTracking {
        __Cr___optional_destruct_base_85709::<DisableTemporaryObjectTracking>::__Cr_reset_79bb1(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DisableTemporaryObjectTracking::__Cr___construct_Debug_ptr_Debug_ptr_ref_163_e0639(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_DisableTemporaryObjectTracking::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<DisallowJavascriptExecution, __optional_move_base_DisallowJavascriptExecution_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<DisallowJavascriptExecution, __optional_move_base_DisallowJavascriptExecution_0>,
    ) {
        __Cr_optional_695cf::<DisallowJavascriptExecution, __optional_move_base_DisallowJavascriptExecution_0>::__Cr_dtor_024c7(this)
    }
}

impl __Cr_optional_695cf<DisallowJavascriptExecution, __optional_move_base_DisallowJavascriptExecution_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_024c7(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            DisallowJavascriptExecution,
            __optional_move_base_DisallowJavascriptExecution_0,
        >::__Cr_dtor_6f170(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DisallowJavascriptExecution,
                __optional_move_base_DisallowJavascriptExecution_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_68d91(this: *mut Self) -> *mut DisallowJavascriptExecution {
        __Cr___optional_destruct_base_85709::<DisallowJavascriptExecution>::__Cr_reset_5c297(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DisallowJavascriptExecution::__Cr___construct_163_517d8(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_DisallowJavascriptExecution::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>,
    ) {
        __Cr_optional_695cf::<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>::__Cr_dtor_cfacc(this)
    }
}

impl __Cr_optional_695cf<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013> {
    #[inline]
    pub unsafe fn __Cr_dtor_cfacc(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>::__Cr_dtor_95878(this as *mut __Cr___optional_move_assign_base_a32dd<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_ec6c9(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut DisallowSideEffectsInInterruptHandler {
        __Cr___optional_destruct_base_85709::<DisallowSideEffectsInInterruptHandler>::__Cr_reset_9d5ee(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_4047::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_07b6d(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_4047::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>,
    ) {
        __Cr_optional_695cf::<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>::__Cr_dtor_1890b(
            this,
        )
    }
}

impl __Cr_optional_695cf<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_1890b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>::__Cr_dtor_a5d62(this as *mut __Cr___optional_move_assign_base_a32dd<EmbedderStackStateScope, __optional_move_base_EmbedderStackStateScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_Heap_ptr_df89(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *mut EmbedderStackStateOrigin,
        __args_3: *mut EmbedderStackState,
    ) -> *mut EmbedderStackStateScope {
        __Cr___optional_destruct_base_85709::<EmbedderStackStateScope>::__Cr_reset_085d3(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_EmbedderStackStateScope::__construct_Heap_ptr_8b9b(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_EmbedderStackStateScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_FastJsonStringifier_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_FastJsonStringifier_u16) {
        optional_FastJsonStringifier_u16::__Cr_dtor_7b0d9(this)
    }
}

impl optional_FastJsonStringifier_u16 {
    #[inline]
    pub unsafe fn __Cr_dtor_7b0d9(this: *mut Self) {
        __optional_move_assign_base_FastJsonStringifier_u16_0::__Cr_dtor_92f28(
            this as *mut __optional_move_assign_base_FastJsonStringifier_u16_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_174c5(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut FastJsonStringifier<u16> {
        __Cr___optional_destruct_base_85709::<FastJsonStringifier<u16>>::__Cr_reset_98d5e(
            this as *mut __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>>,
        );
        __optional_storage_base_FastJsonStringifier_u16::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_407b0(
            this as *mut __optional_storage_base_FastJsonStringifier_u16,
            *__args,
        );
        __optional_storage_base_FastJsonStringifier_u16::__Cr___get_724cd(
            this as *mut __optional_storage_base_FastJsonStringifier_u16,
        )
    }
}

impl __Cr_optional_695cf<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_784e6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_dtor_fb23d(this as *mut __Cr___optional_move_assign_base_a32dd<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_632ae(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut GlobalSafepointScope {
        __Cr___optional_destruct_base_85709::<GlobalSafepointScope>::__Cr_reset_35042(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_GlobalSafepointScope::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_ca21f(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_GlobalSafepointScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>,
    ) {
        __Cr_optional_695cf::<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>::__Cr_dtor_3ea10(
            this,
        )
    }
}

impl __Cr_optional_695cf<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3ea10(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>::__Cr_dtor_221bb(this as *mut __Cr___optional_move_assign_base_a32dd<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Heap_ptr_0_Heap_ptr_ref_467_ab978(
        this: *mut Self,
        __args: *mut *mut Heap,
    ) -> *mut IgnoreLocalGCRequests {
        __Cr___optional_destruct_base_85709::<IgnoreLocalGCRequests>::__Cr_reset_4ace3(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_IgnoreLocalGCRequests::__Cr___construct_Heap_ptr_Heap_ptr_ref_163_316c4(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_IgnoreLocalGCRequests::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>) {
        __Cr_optional_695cf::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_dtor_4f529(this)
    }
}

impl __Cr_optional_695cf<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_4f529(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_dtor_d290e(this as *mut __Cr___optional_move_assign_base_a32dd<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_80816(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut Isolate_ExceptionScope {
        __Cr___optional_destruct_base_85709::<Isolate_ExceptionScope>::__Cr_reset_88dfb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ExceptionScope::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_30580(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_ExceptionScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f5cb7(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_dtor_cd807(this as *mut __Cr___optional_move_assign_base_a32dd<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>);
    }

    #[inline]
    pub unsafe fn ctor_IsolateSafepointScope_0(this: *mut Self, __v: *mut IsolateSafepointScope) {
        __Cr___optional_move_assign_base_a32dd::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::ctor_in_place_t_IsolateSafepointScope_ref(this as *mut __Cr___optional_move_assign_base_a32dd<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Heap_ptr_0_Heap_ptr_ref_467_74f5e(
        this: *mut Self,
        __args: *mut *mut Heap,
    ) -> *mut IsolateSafepointScope {
        __Cr___optional_destruct_base_85709::<IsolateSafepointScope>::__Cr_reset_33546(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_IsolateSafepointScope::__Cr___construct_Heap_ptr_Heap_ptr_ref_163_1dc95(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_IsolateSafepointScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_95a2d(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>::__Cr_dtor_bb164(this as *mut __Cr___optional_move_assign_base_a32dd<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_d4b87(this: *mut Self) -> *mut LinearAreaOriginalData {
        __Cr___optional_destruct_base_85709::<LinearAreaOriginalData>::__Cr_reset_41e88(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_LinearAreaOriginalData::__Cr___construct_163_2ffb4(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_LinearAreaOriginalData::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_61341(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_18e54(
            this as *mut __Cr___optional_move_assign_base_a32dd<MainAllocator, __optional_move_base_MainAllocator_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_Heap_ptr_ref_438c(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *mut *mut CompactionSpace,
        __args_3: *const MainAllocator_InGCTag,
    ) -> *mut MainAllocator {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_reset_76b0f(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
        __optional_storage_base_MainAllocator::__construct_Heap_ptr_ref_T_InGCTag_ref_163::<CompactionSpace>(
            this as *mut __optional_storage_base_MainAllocator,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_MainAllocator::__Cr___get_724cd(this as *mut __optional_storage_base_MainAllocator)
    }

    #[inline]
    pub unsafe fn emplace_Heap_ptr_ref_db33(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *const *mut NewSpace,
        __args_3: *const MainAllocator_InGCTag,
    ) -> *mut MainAllocator {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_reset_76b0f(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
        __optional_storage_base_MainAllocator::__construct_Heap_ptr_ref_T_InGCTag_ref_163::<NewSpace>(
            this as *mut __optional_storage_base_MainAllocator,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_MainAllocator::__Cr___get_724cd(this as *mut __optional_storage_base_MainAllocator)
    }

    #[inline]
    pub unsafe fn emplace_3222(
        this: *mut Self,
        __args: *mut *mut LocalHeap,
        __args_2: *mut *mut OldSpace,
        __args_3: *const StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *const *mut LinearAllocationArea,
    ) -> *mut MainAllocator {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_reset_76b0f(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
        __optional_storage_base_MainAllocator::__construct_d51e(
            this as *mut __optional_storage_base_MainAllocator,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        __optional_storage_base_MainAllocator::__Cr___get_724cd(this as *mut __optional_storage_base_MainAllocator)
    }

    #[inline]
    pub unsafe fn emplace_c309(
        this: *mut Self,
        __args: *mut *mut LocalHeap,
        __args_2: *mut *mut SpaceWithLinearArea,
        __args_3: *const StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *const *mut LinearAllocationArea,
    ) -> *mut MainAllocator {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_reset_76b0f(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
        __optional_storage_base_MainAllocator::__construct_03f1(
            this as *mut __optional_storage_base_MainAllocator,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        __optional_storage_base_MainAllocator::__Cr___get_724cd(this as *mut __optional_storage_base_MainAllocator)
    }
}

impl __Cr_optional_695cf<MarkingWorklists_Local, __optional_move_base_Local_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e2621(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_dtor_40dd0(
            this as *mut __Cr___optional_move_assign_base_a32dd<MarkingWorklists_Local, __optional_move_base_Local_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_MarkingWorklists_ptr_0(
        this: *mut Self,
        __args: *mut *mut MarkingWorklists,
    ) -> *mut MarkingWorklists_Local {
        __Cr___optional_destruct_base_85709::<MarkingWorklists_Local>::__Cr_reset_0878b(
            this as *mut __Cr___optional_destruct_base_85709<MarkingWorklists_Local>,
        );
        __optional_storage_base_Local::__construct_MarkingWorklists_ptr(
            this as *mut __optional_storage_base_Local,
            *__args,
        );
        __optional_storage_base_Local::__Cr___get_724cd(this as *mut __optional_storage_base_Local)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<
        MemoryAllocator_MemoryChunkAllocationResult,
        __optional_move_base_MemoryChunkAllocationResult_0,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
    ) {
        __Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_dtor_e4319(this)
    }
}

impl
    __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>
{
    #[inline]
    pub unsafe fn __Cr_dtor_e4319(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_dtor_97a6b(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_MemoryChunkAllocationResult_0(
        this: *mut Self,
        __v: *mut MemoryAllocator_MemoryChunkAllocationResult,
    ) {
        __Cr___optional_move_assign_base_a32dd::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::ctor_in_place_t_MemoryChunkAllocationResult_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn op_assign_optional_MemoryChunkAllocationResult_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::op_assign___optional_move_assign_base_MemoryChunkAllocationResult_0_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >,
        );
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>,
    ) {
        __Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::__Cr_dtor_31ce6(this)
    }
}

impl __Cr_optional_695cf<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_31ce6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            MemoryPool_PooledVirtualMemory,
            __optional_move_base_PooledVirtualMemory_0,
        >::__Cr_dtor_356a0(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryPool_PooledVirtualMemory,
                __optional_move_base_PooledVirtualMemory_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_PooledVirtualMemory_0(this: *mut Self, __v: *mut MemoryPool_PooledVirtualMemory) {
        __Cr___optional_move_assign_base_a32dd::<
            MemoryPool_PooledVirtualMemory,
            __optional_move_base_PooledVirtualMemory_0,
        >::ctor_in_place_t_PooledVirtualMemory_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MemoryPool_PooledVirtualMemory,
                __optional_move_base_PooledVirtualMemory_0,
            >,
            in_place,
            __v,
        );
    }
}

impl __Cr_optional_695cf<OFStream, __optional_move_base_OFStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f8c1f(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<OFStream, __optional_move_base_OFStream_0>::__Cr_dtor_33c13(
            this as *mut __Cr___optional_move_assign_base_a32dd<OFStream, __optional_move_base_OFStream_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace__IO_FILE_ptr_ref_0(this: *mut Self, __args: *mut *mut _IO_FILE) -> *mut OFStream {
        __Cr___optional_destruct_base_85709::<OFStream>::__Cr_reset_4d625(
            this as *mut __Cr___optional_destruct_base_85709<OFStream>,
        );
        __optional_storage_base_OFStream::__construct__IO_FILE_ptr_ref(
            this as *mut __optional_storage_base_OFStream,
            *__args,
        );
        __optional_storage_base_OFStream::__Cr___get_724cd(this as *mut __optional_storage_base_OFStream)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<OptionalTimedHistogramScope, __optional_move_base_OptionalTimedHistogramScope_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<OptionalTimedHistogramScope, __optional_move_base_OptionalTimedHistogramScope_0>,
    ) {
        __Cr_optional_695cf::<OptionalTimedHistogramScope, __optional_move_base_OptionalTimedHistogramScope_0>::__Cr_dtor_b2e79(this)
    }
}

impl __Cr_optional_695cf<OptionalTimedHistogramScope, __optional_move_base_OptionalTimedHistogramScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b2e79(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            OptionalTimedHistogramScope,
            __optional_move_base_OptionalTimedHistogramScope_0,
        >::__Cr_dtor_9719c(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                OptionalTimedHistogramScope,
                __optional_move_base_OptionalTimedHistogramScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_6c9e(
        this: *mut Self,
        __args: *mut *mut TimedHistogram,
        __args_2: *mut *mut Isolate,
        __args_3: *mut OptionalTimedHistogramScopeMode,
    ) -> *mut OptionalTimedHistogramScope {
        __Cr___optional_destruct_base_85709::<OptionalTimedHistogramScope>::__Cr_reset_1dd4a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_OptionalTimedHistogramScope::__construct_69c8(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_OptionalTimedHistogramScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>) {
        __Cr_optional_695cf::<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>::__Cr_dtor_19094(this)
    }
}

impl __Cr_optional_695cf<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_19094(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>::__Cr_dtor_0998a(this as *mut __Cr___optional_move_assign_base_a32dd<ParkedMutexGuard, __optional_move_base_ParkedMutexGuard_0>);
    }

    #[inline]
    pub unsafe fn emplace_LocalIsolate_ptr_Mutex_ptr_0(
        this: *mut Self,
        __args: *mut *mut LocalIsolate,
        __args_2: *mut *mut Mutex,
    ) -> *mut ParkedMutexGuard {
        __Cr___optional_destruct_base_85709::<ParkedMutexGuard>::__Cr_reset_ac489(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ParkedMutexGuard::__construct_LocalIsolate_ptr_Mutex_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_ParkedMutexGuard::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_BlockState_871df {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_BlockState_871df) {
        __Cr_optional_BlockState_871df::__Cr_dtor_f3155(this)
    }
}

impl rt::Destroy for __Cr_optional_BlockState_32e4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_BlockState_32e4b) {
        __Cr_optional_BlockState_32e4b::__Cr_dtor_f3155(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<PooledPage, __optional_move_base_PooledPage_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<PooledPage, __optional_move_base_PooledPage_0>) {
        __Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_dtor_bf48e(this)
    }
}

impl __Cr_optional_695cf<PooledPage, __optional_move_base_PooledPage_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bf48e(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_dtor_5f742(
            this as *mut __Cr___optional_move_assign_base_a32dd<PooledPage, __optional_move_base_PooledPage_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_PooledPage_0(this: *mut Self, __v: *mut PooledPage) {
        __Cr___optional_move_assign_base_a32dd::<PooledPage, __optional_move_base_PooledPage_0>::ctor_in_place_t_PooledPage_ref(this as *mut __Cr___optional_move_assign_base_a32dd<PooledPage, __optional_move_base_PooledPage_0>, in_place, __v);
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>,
    ) {
        __Cr_optional_695cf::<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>::__Cr_dtor_c5995(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>) {
        __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_dtor_36c17(this)
    }
}

impl __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_36c17(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_dtor_a0f97(this as *mut __Cr___optional_move_assign_base_a32dd<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
    }

    #[inline]
    pub unsafe fn new_i8_array_ref_0(__v: *const [i8; 22]) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                RwxMemoryWriteScope,
                __optional_move_base_RwxMemoryWriteScope_0,
            >::new_in_place_t_i8_array_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<SafepointScope, __optional_move_base_SafepointScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<SafepointScope, __optional_move_base_SafepointScope_0>) {
        __Cr_optional_695cf::<SafepointScope, __optional_move_base_SafepointScope_0>::__Cr_dtor_536e7(this)
    }
}

impl __Cr_optional_695cf<SafepointScope, __optional_move_base_SafepointScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_536e7(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SafepointScope, __optional_move_base_SafepointScope_0>::__Cr_dtor_7d06a(this as *mut __Cr___optional_move_assign_base_a32dd<SafepointScope, __optional_move_base_SafepointScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_Isolate_ptr_c898(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const GlobalSafepointForSharedSpaceIsolateTag,
    ) -> *mut SafepointScope {
        __Cr___optional_destruct_base_85709::<SafepointScope>::__Cr_reset_e2bc4(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_SafepointScope::__construct_Isolate_ptr_f5e1(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_SafepointScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7de75(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>::__Cr_dtor_3a91d(this as *mut __Cr___optional_move_assign_base_a32dd<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_3789a(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut SetCurrentIsolateScope {
        __Cr___optional_destruct_base_85709::<SetCurrentIsolateScope>::__Cr_reset_e11da(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_SetCurrentIsolateScope::__Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_cc1b7(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_SetCurrentIsolateScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>,
    ) {
        __Cr_optional_695cf::<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>::__Cr_dtor_ea49b(this)
    }
}

impl __Cr_optional_695cf<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8> {
    #[inline]
    pub unsafe fn __Cr_dtor_ea49b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>::__Cr_dtor_5bb0f(this as *mut __Cr___optional_move_assign_base_a32dd<SharedObjectConditionalSafePublishGuard, __optional_move_base_18f8>);
    }

    #[inline]
    pub unsafe fn emplace_HeapObject_ptr_AllocationType_0(
        this: *mut Self,
        __args: *mut *mut HeapObject,
        __args_2: *mut AllocationType,
    ) -> *mut SharedObjectConditionalSafePublishGuard {
        __Cr___optional_destruct_base_85709::<SharedObjectConditionalSafePublishGuard>::__Cr_reset_1788d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_099c::__construct_HeapObject_ptr_AllocationType(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_099c::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<StdoutStream, __optional_move_base_StdoutStream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b1d4e(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<StdoutStream, __optional_move_base_StdoutStream_0>::__Cr_dtor_ad40c(
            this as *mut __Cr___optional_move_assign_base_a32dd<StdoutStream, __optional_move_base_StdoutStream_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_6b1a2(this: *mut Self) -> *mut StdoutStream {
        __Cr___optional_destruct_base_85709::<StdoutStream>::__Cr_reset_74352(
            this as *mut __Cr___optional_destruct_base_85709<StdoutStream>,
        );
        __optional_storage_base_StdoutStream::__Cr___construct_163_e2e21(
            this as *mut __optional_storage_base_StdoutStream,
        );
        __optional_storage_base_StdoutStream::__Cr___get_724cd(this as *mut __optional_storage_base_StdoutStream)
    }
}

impl rt::Destroy for __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>) {
        __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_dtor_c5995(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<SuppressDebug, __optional_move_base_SuppressDebug_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<SuppressDebug, __optional_move_base_SuppressDebug_0>) {
        __Cr_optional_695cf::<SuppressDebug, __optional_move_base_SuppressDebug_0>::__Cr_dtor_7fe44(this)
    }
}

impl __Cr_optional_695cf<SuppressDebug, __optional_move_base_SuppressDebug_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7fe44(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SuppressDebug, __optional_move_base_SuppressDebug_0>::__Cr_dtor_102fd(
            this as *mut __Cr___optional_move_assign_base_a32dd<SuppressDebug, __optional_move_base_SuppressDebug_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Debug_ptr_0_Debug_ptr_ref_467_6d4e3(
        this: *mut Self,
        __args: *mut *mut Debug,
    ) -> *mut SuppressDebug {
        __Cr___optional_destruct_base_85709::<SuppressDebug>::__Cr_reset_17b95(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_SuppressDebug::__Cr___construct_Debug_ptr_Debug_ptr_ref_163_bdf76(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_SuppressDebug::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>,
    ) {
        __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_dtor_a26f3(this)
    }
}

impl __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a26f3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::__Cr_dtor_7eb1a(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_JitPageReference_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::ctor___optional_move_assign_base_JitPageReference_0_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn new_JitPageReference_0(__v: *mut ThreadIsolation_JitPageReference) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                ThreadIsolation_JitPageReference,
                __optional_move_base_JitPageReference_0,
            >::new_in_place_t_JitPageReference_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>) {
        __Cr_optional_695cf::<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>::__Cr_dtor_00dca(this)
    }
}

impl __Cr_optional_695cf<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_00dca(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>::__Cr_dtor_cd406(this as *mut __Cr___optional_move_assign_base_a32dd<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_TimedHistogram_ptr_0(
        this: *mut Self,
        __args: *mut *mut TimedHistogram,
    ) -> *mut TimedHistogramScope {
        __Cr___optional_destruct_base_85709::<TimedHistogramScope>::__Cr_reset_6ca1e(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_TimedHistogramScope::__construct_TimedHistogram_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_TimedHistogramScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_605b(
        this: *mut Self,
        __args: *mut *mut TimedHistogram,
        __args_2: *mut *mut Isolate,
    ) -> *mut TimedHistogramScope {
        __Cr___optional_destruct_base_85709::<TimedHistogramScope>::__Cr_reset_6ca1e(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_TimedHistogramScope::__construct_e0d2(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_TimedHistogramScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0>) {
        __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_dtor_cf899(this)
    }
}

impl __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_cf899(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_dtor_90872(
            this as *mut __Cr___optional_move_assign_base_a32dd<UnparkedScope, __optional_move_base_UnparkedScope_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_LocalIsolate_ptr_0(this: *mut Self, __args: *mut *mut LocalIsolate) -> *mut UnparkedScope {
        __Cr___optional_destruct_base_85709::<UnparkedScope>::__Cr_reset_c120d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_UnparkedScope::__construct_LocalIsolate_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_UnparkedScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_VMState_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_VMState_1) { optional_VMState_1::__Cr_dtor_6dfd3(this) }
}

impl rt::Destroy for __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0>) {
        __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_dtor_6a243(this)
    }
}

impl __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_6a243(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_dtor_001d1(
            this as *mut __Cr___optional_move_assign_base_a32dd<VirtualMemory, __optional_move_base_VirtualMemory_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_VirtualMemory_0(this: *mut Self, __v: *mut VirtualMemory) {
        __Cr___optional_move_assign_base_a32dd::<VirtualMemory, __optional_move_base_VirtualMemory_0>::ctor_in_place_t_VirtualMemory_ref(this as *mut __Cr___optional_move_assign_base_a32dd<VirtualMemory, __optional_move_base_VirtualMemory_0>, in_place, __v);
    }

    /// LWG2756
    #[inline]
    pub unsafe fn op_assign_VirtualMemory_0(this: *mut Self, __v: *mut VirtualMemory) -> *mut Self {
        if __optional_storage_base_VirtualMemory::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            VirtualMemory::op_assign(
                __optional_storage_base_VirtualMemory::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_VirtualMemory::__construct_VirtualMemory(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7b62e(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Zone, __optional_move_base_Zone_0>::__Cr_dtor_907d1(
            this as *mut __Cr___optional_move_assign_base_a32dd<Zone, __optional_move_base_Zone_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_a297(
        this: *mut Self,
        __args: *mut *mut AccountingAllocator,
        __args_2: *const [i8; 22],
    ) -> *mut Zone {
        __Cr___optional_destruct_base_85709::<Zone>::__Cr_reset_5c9d2(
            this as *mut __Cr___optional_destruct_base_85709<Zone>,
        );
        __optional_storage_base_Zone::__construct_7f61(this as *mut __optional_storage_base_Zone, *__args, __args_2);
        __optional_storage_base_Zone::__Cr___get_724cd(this as *mut __optional_storage_base_Zone)
    }
}

impl rt::Destroy for optional_ZoneMap_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneMap_i32_i32) { optional_ZoneMap_i32_i32::__Cr_dtor_a61c0(this) }
}

impl optional_ZoneMap_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_a61c0(this: *mut Self) {
        __optional_move_assign_base_ZoneMap_i32_i32_0::__Cr_dtor_befe0(
            this as *mut __optional_move_assign_base_ZoneMap_i32_i32_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_ZoneMap_i32_i32_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_ZoneMap_i32_i32_0::ctor___optional_move_assign_base_ZoneMap_i32_i32_0_ref(
            this as *mut __optional_move_assign_base_ZoneMap_i32_i32_0,
            p1 as *mut __optional_move_assign_base_ZoneMap_i32_i32_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Zone_ptr_ref_0_Zone_ptr_ref_467_aaea3(
        this: *mut Self,
        __args: *mut *mut Zone,
    ) -> *mut internal_ZoneMap_10317<i32, i32> {
        __optional_destruct_base_ZoneMap_i32_i32_0::__Cr_reset_745b9(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_ZoneMap_i32_i32::__Cr___construct_Zone_ptr_ref_Zone_ptr_ref_163_d9eb5(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_ZoneMap_i32_i32::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_ZoneVector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneVector_u8) { optional_ZoneVector_u8::__Cr_dtor_c5995(this) }
}

impl rt::Destroy for __Cr_optional_695cf<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>,
    ) {
        __Cr_optional_695cf::<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>::__Cr_dtor_eb68a(
            this,
        )
    }
}

impl __Cr_optional_695cf<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_eb68a(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>::__Cr_dtor_50a9d(this as *mut __Cr___optional_move_assign_base_a32dd<BytecodeOffsetIterator, __optional_move_base_BytecodeOffsetIterator_0>);
    }

    #[inline]
    pub unsafe fn emplace_c945(
        this: *mut Self,
        __args: *mut Handle<TrustedByteArray>,
        __args_2: *mut Handle<BytecodeArray>,
    ) -> *mut BytecodeOffsetIterator {
        __Cr___optional_destruct_base_85709::<BytecodeOffsetIterator>::__Cr_reset_6148f(
            this as *mut __Cr___optional_destruct_base_85709<BytecodeOffsetIterator>,
        );
        __optional_storage_base_BytecodeOffsetIterator::__construct_cc27(
            this as *mut __optional_storage_base_BytecodeOffsetIterator,
            *__args,
            *__args_2,
        );
        __optional_storage_base_BytecodeOffsetIterator::__Cr___get_724cd(
            this as *mut __optional_storage_base_BytecodeOffsetIterator,
        )
    }
}

impl __Cr_optional_695cf<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e6a1d(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            CodeAssemblerCompilationJob_TFDataAndPipeline,
            __optional_move_base_TFDataAndPipeline_0,
        >::__Cr_dtor_31613(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                CodeAssemblerCompilationJob_TFDataAndPipeline,
                __optional_move_base_TFDataAndPipeline_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_6150(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerTurboshaftCompilationJob,
    ) -> *mut CodeAssemblerCompilationJob_TFDataAndPipeline {
        __Cr___optional_destruct_base_85709::<CodeAssemblerCompilationJob_TFDataAndPipeline>::__Cr_reset_42766(
            this as *mut __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline>,
        );
        __optional_storage_base_TFDataAndPipeline::__construct_eb24(
            this as *mut __optional_storage_base_TFDataAndPipeline,
            *__args,
        );
        __optional_storage_base_TFDataAndPipeline::__Cr___get_724cd(
            this as *mut __optional_storage_base_TFDataAndPipeline,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>) {
        __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_dtor_c5995(this)
    }
}

impl __Cr_optional_695cf<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8e4dc(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            PipelineCompilationJob_PipelineState,
            __optional_move_base_PipelineState_0,
        >::__Cr_dtor_0c9ca(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                PipelineCompilationJob_PipelineState,
                __optional_move_base_PipelineState_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_f7b2(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Isolate,
        __args_3: Handle<SharedFunctionInfo>,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut ZoneStats,
    ) {
        __Cr___optional_move_assign_base_a32dd::<
            PipelineCompilationJob_PipelineState,
            __optional_move_base_PipelineState_0,
        >::ctor_in_place_t_Isolate_ptr_ref_Handle_SharedFunctio(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                PipelineCompilationJob_PipelineState,
                __optional_move_base_PipelineState_0,
            >,
            in_place,
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl optional_d7a1 {
    #[inline]
    pub unsafe fn __Cr_dtor_b7693(this: *mut Self) {
        __optional_move_assign_base_385e::__Cr_dtor_389e4(this as *mut __optional_move_assign_base_385e);
    }

    #[inline]
    pub unsafe fn emplace_5310(
        this: *mut Self,
        __args: *mut Assembler_ee4f,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_ee4f> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_ee4f>>::__Cr_reset_b4aa1(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2587::__construct_f140(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_2587::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_8909 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_8909) { optional_8909::__Cr_dtor_2a61f(this) }
}

impl optional_8909 {
    #[inline]
    pub unsafe fn __Cr_dtor_2a61f(this: *mut Self) {
        __optional_move_assign_base_5b5e::__Cr_dtor_93cde(this as *mut __optional_move_assign_base_5b5e);
    }

    #[inline]
    pub unsafe fn emplace_6a50(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_18f2,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_18f2> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_18f2>>::__Cr_reset_b3bfb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_493c::__construct_4a61(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_493c::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_0d0b {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_0d0b) { optional_0d0b::__Cr_dtor_353ae(this) }
}

impl optional_0d0b {
    #[inline]
    pub unsafe fn __Cr_dtor_353ae(this: *mut Self) {
        __optional_move_assign_base_a11d::__Cr_dtor_daabe(this as *mut __optional_move_assign_base_a11d);
    }

    #[inline]
    pub unsafe fn emplace_0e97(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_a18e,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_a18e> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_a18e>>::__Cr_reset_c2d51(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_aa5e::__construct_46be(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_aa5e::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_8ffe {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_8ffe) { optional_8ffe::__Cr_dtor_de2af(this) }
}

impl optional_8ffe {
    #[inline]
    pub unsafe fn __Cr_dtor_de2af(this: *mut Self) {
        __optional_move_assign_base_b595::__Cr_dtor_11029(this as *mut __optional_move_assign_base_b595);
    }

    #[inline]
    pub unsafe fn emplace_4edc(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_81c9,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_81c9> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_81c9>>::__Cr_reset_4681b(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_56c2::__construct_8480(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_56c2::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_7c18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_7c18) { optional_7c18::__Cr_dtor_8f97e(this) }
}

impl optional_7c18 {
    #[inline]
    pub unsafe fn __Cr_dtor_8f97e(this: *mut Self) {
        __optional_move_assign_base_dffe::__Cr_dtor_2e6c5(this as *mut __optional_move_assign_base_dffe);
    }

    #[inline]
    pub unsafe fn emplace_83f6(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_83cf,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_83cf> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_83cf>>::__Cr_reset_bb45d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_180a::__construct_e0d3(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_180a::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_381f {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_381f) { optional_381f::__Cr_dtor_8d891(this) }
}

impl optional_381f {
    #[inline]
    pub unsafe fn __Cr_dtor_8d891(this: *mut Self) {
        __optional_move_assign_base_5abe::__Cr_dtor_d14f4(this as *mut __optional_move_assign_base_5abe);
    }

    #[inline]
    pub unsafe fn emplace_b379(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_0103,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_0103> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_0103>>::__Cr_reset_0fcf2(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_e8b9::__construct_b06b(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_e8b9::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_00e0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_00e0) { optional_00e0::__Cr_dtor_1a844(this) }
}

impl optional_00e0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1a844(this: *mut Self) {
        __optional_move_assign_base_90cb::__Cr_dtor_026f1(this as *mut __optional_move_assign_base_90cb);
    }

    #[inline]
    pub unsafe fn emplace_ff2e(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_ba3d,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_ba3d> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>::__Cr_reset_5098d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ede1::__construct_67d2(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_ede1::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_77dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_77dc) { optional_77dc::__Cr_dtor_c88e8(this) }
}

impl optional_77dc {
    #[inline]
    pub unsafe fn __Cr_dtor_c88e8(this: *mut Self) {
        __optional_move_assign_base_97ad::__Cr_dtor_7c1fa(this as *mut __optional_move_assign_base_97ad);
    }

    #[inline]
    pub unsafe fn emplace_7654(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_23d7,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_23d7> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_23d7>>::__Cr_reset_1fd85(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_14f6::__construct_ad61(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_14f6::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_985c {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_985c) { optional_985c::__Cr_dtor_31a44(this) }
}

impl optional_985c {
    #[inline]
    pub unsafe fn __Cr_dtor_31a44(this: *mut Self) {
        __optional_move_assign_base_4ad8::__Cr_dtor_c05fa(this as *mut __optional_move_assign_base_4ad8);
    }

    #[inline]
    pub unsafe fn emplace_f725(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_e513,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_e513> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_e513>>::__Cr_reset_e0794(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_19db::__construct_c0f7(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_19db::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_4703 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_4703) { optional_4703::__Cr_dtor_56a17(this) }
}

impl optional_4703 {
    #[inline]
    pub unsafe fn __Cr_dtor_56a17(this: *mut Self) {
        __optional_move_assign_base_0c33::__Cr_dtor_5fbce(this as *mut __optional_move_assign_base_0c33);
    }

    #[inline]
    pub unsafe fn emplace_e687(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_8128,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_8128> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_8128>>::__Cr_reset_0f0fd(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_1ff5::__construct_914c(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_1ff5::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_252e {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_252e) { optional_252e::__Cr_dtor_c1565(this) }
}

impl optional_252e {
    #[inline]
    pub unsafe fn __Cr_dtor_c1565(this: *mut Self) {
        __optional_move_assign_base_cff1::__Cr_dtor_5d74e(this as *mut __optional_move_assign_base_cff1);
    }

    #[inline]
    pub unsafe fn emplace_583a(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_9720,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_9720> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_9720>>::__Cr_reset_8e360(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_5e5b::__construct_d5c3(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_5e5b::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_19b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_19b0) { optional_19b0::__Cr_dtor_fa36a(this) }
}

impl optional_19b0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fa36a(this: *mut Self) {
        __optional_move_assign_base_71b1::__Cr_dtor_441a7(this as *mut __optional_move_assign_base_71b1);
    }

    #[inline]
    pub unsafe fn emplace_862d(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_0a00,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_0a00> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_0a00>>::__Cr_reset_6143a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_04ff::__construct_66ff(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_04ff::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_2183 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2183) { optional_2183::__Cr_dtor_860d9(this) }
}

impl optional_2183 {
    #[inline]
    pub unsafe fn __Cr_dtor_860d9(this: *mut Self) {
        __optional_move_assign_base_e7c2::__Cr_dtor_c440b(this as *mut __optional_move_assign_base_e7c2);
    }

    #[inline]
    pub unsafe fn emplace_b962(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_5b86,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_5b86> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_5b86>>::__Cr_reset_dc85c(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_c663::__construct_1e42(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_c663::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_e447 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_e447) { optional_e447::__Cr_dtor_21c54(this) }
}

impl optional_e447 {
    #[inline]
    pub unsafe fn __Cr_dtor_21c54(this: *mut Self) {
        __optional_move_assign_base_44bd::__Cr_dtor_41ad2(this as *mut __optional_move_assign_base_44bd);
    }

    #[inline]
    pub unsafe fn emplace_0bcc(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_9ab6,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_9ab6> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>::__Cr_reset_ea5d8(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_b01d::__construct_9768(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_b01d::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_d5d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_d5d3) { optional_d5d3::__Cr_dtor_b48b5(this) }
}

impl optional_d5d3 {
    #[inline]
    pub unsafe fn __Cr_dtor_b48b5(this: *mut Self) {
        __optional_move_assign_base_6594::__Cr_dtor_12110(this as *mut __optional_move_assign_base_6594);
    }

    #[inline]
    pub unsafe fn emplace_2f59(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_1865,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_1865> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_1865>>::__Cr_reset_58a2f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_199b::__construct_2869(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_199b::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_5b5c {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_5b5c) { optional_5b5c::__Cr_dtor_e2892(this) }
}

impl optional_5b5c {
    #[inline]
    pub unsafe fn __Cr_dtor_e2892(this: *mut Self) {
        __optional_move_assign_base_41a5::__Cr_dtor_df042(this as *mut __optional_move_assign_base_41a5);
    }

    #[inline]
    pub unsafe fn emplace_8876(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_7bc5,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_7bc5> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>::__Cr_reset_3ce9e(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_342b::__construct_81c5(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_342b::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_7ba1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_7ba1) { optional_7ba1::__Cr_dtor_ff669(this) }
}

impl optional_7ba1 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff669(this: *mut Self) {
        __optional_move_assign_base_fc4e::__Cr_dtor_911a4(this as *mut __optional_move_assign_base_fc4e);
    }

    #[inline]
    pub unsafe fn emplace_ce63(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_46d9,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_46d9> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_46d9>>::__Cr_reset_64329(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_b777::__construct_8b8e(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_b777::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_183a {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_183a) { optional_183a::__Cr_dtor_155f4(this) }
}

impl optional_183a {
    #[inline]
    pub unsafe fn __Cr_dtor_155f4(this: *mut Self) {
        __optional_move_assign_base_ae87::__Cr_dtor_96481(this as *mut __optional_move_assign_base_ae87);
    }

    #[inline]
    pub unsafe fn emplace_cfb4(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_c1bf,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_c1bf> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>::__Cr_reset_7ae6a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_14db::__construct_590a(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_14db::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_b1c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_b1c9) { optional_b1c9::__Cr_dtor_43d49(this) }
}

impl optional_b1c9 {
    #[inline]
    pub unsafe fn __Cr_dtor_43d49(this: *mut Self) {
        __optional_move_assign_base_f786::__Cr_dtor_587d2(this as *mut __optional_move_assign_base_f786);
    }

    #[inline]
    pub unsafe fn emplace_4904(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_242c,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_242c> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_242c>>::__Cr_reset_dcfc7(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_b4dd::__construct_831a(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_b4dd::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_d4e0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_d4e0) { optional_d4e0::__Cr_dtor_11eae(this) }
}

impl optional_d4e0 {
    #[inline]
    pub unsafe fn __Cr_dtor_11eae(this: *mut Self) {
        __optional_move_assign_base_d0f6::__Cr_dtor_95f36(this as *mut __optional_move_assign_base_d0f6);
    }

    #[inline]
    pub unsafe fn emplace_ab9d(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_a13d,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_a13d> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_a13d>>::__Cr_reset_10664(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8566::__construct_2e00(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_8566::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_24a9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_24a9) { optional_24a9::__Cr_dtor_0ddc1(this) }
}

impl optional_24a9 {
    #[inline]
    pub unsafe fn __Cr_dtor_0ddc1(this: *mut Self) {
        __optional_move_assign_base_cff2::__Cr_dtor_3a145(this as *mut __optional_move_assign_base_cff2);
    }

    #[inline]
    pub unsafe fn emplace_ce9c(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_c47c,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_c47c> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_c47c>>::__Cr_reset_37403(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_291d::__construct_e521(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_291d::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_bbc4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_bbc4) { optional_bbc4::__Cr_dtor_449c7(this) }
}

impl optional_bbc4 {
    #[inline]
    pub unsafe fn __Cr_dtor_449c7(this: *mut Self) {
        __optional_move_assign_base_0bb8::__Cr_dtor_e96fa(this as *mut __optional_move_assign_base_0bb8);
    }

    #[inline]
    pub unsafe fn emplace_b52c(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_bef9,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_bef9> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_bef9>>::__Cr_reset_f8c5a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_34d3::__construct_4299(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_34d3::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_88a9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_88a9) { optional_88a9::__Cr_dtor_ab020(this) }
}

impl optional_88a9 {
    #[inline]
    pub unsafe fn __Cr_dtor_ab020(this: *mut Self) {
        __optional_move_assign_base_a287::__Cr_dtor_6ce0f(this as *mut __optional_move_assign_base_a287);
    }

    #[inline]
    pub unsafe fn emplace_463e(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_WasmRevecReducer,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>::__Cr_reset_e91c8(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_98fc::__construct_6653(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_98fc::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_2af2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2af2) { optional_2af2::__Cr_dtor_12b94(this) }
}

impl optional_2af2 {
    #[inline]
    pub unsafe fn __Cr_dtor_12b94(this: *mut Self) {
        __optional_move_assign_base_8185::__Cr_dtor_2fd2e(this as *mut __optional_move_assign_base_8185);
    }

    #[inline]
    pub unsafe fn emplace_fe48(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_WasmShuffleReducer,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>::__Cr_reset_d1fee(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_522f::__construct_2f58(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_522f::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_4202 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_4202) { optional_4202::__Cr_dtor_bee0c(this) }
}

impl optional_4202 {
    #[inline]
    pub unsafe fn __Cr_dtor_bee0c(this: *mut Self) {
        __optional_move_assign_base_6f36::__Cr_dtor_b2a63(this as *mut __optional_move_assign_base_6f36);
    }

    #[inline]
    pub unsafe fn emplace_90ca(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor>>::__Cr_reset_9d7a9(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_c5ad::__construct_45cb(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_c5ad::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_54ef {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_54ef) { optional_54ef::__Cr_dtor_a4dd0(this) }
}

impl optional_54ef {
    #[inline]
    pub unsafe fn __Cr_dtor_a4dd0(this: *mut Self) {
        __optional_move_assign_base_688e::__Cr_dtor_ba579(this as *mut __optional_move_assign_base_688e);
    }

    #[inline]
    pub unsafe fn emplace_80c2(
        this: *mut Self,
        __args: *mut Assembler_ReschedulingReducer_GraphVisitor,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>::__Cr_reset_b307d(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_287a::__construct_266e(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_287a::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_7f49 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_7f49) { optional_7f49::__Cr_dtor_1ac6a(this) }
}

impl optional_7f49 {
    #[inline]
    pub unsafe fn __Cr_dtor_1ac6a(this: *mut Self) {
        __optional_move_assign_base_36e7::__Cr_dtor_cc5f4(this as *mut __optional_move_assign_base_36e7);
    }

    #[inline]
    pub unsafe fn emplace_f928(
        this: *mut Self,
        __args: *mut Assembler_9a5c,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_9a5c> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_9a5c>>::__Cr_reset_5a504(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_1648::__construct_8d12(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_1648::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f7bfb(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_dtor_bc815(this as *mut __Cr___optional_move_assign_base_a32dd<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>);
    }

    #[inline]
    pub unsafe fn emplace_PipelineData_ptr_9452(
        this: *mut Self,
        __args: *mut *mut PipelineData,
        __args_2: *mut *mut Zone,
        __args_3: *const Graph,
        __args_4: *mut MemoryAnalyzer_AllocationFolding,
        __args_5: *mut bool,
    ) -> *mut MemoryAnalyzer {
        __Cr___optional_destruct_base_85709::<MemoryAnalyzer>::__Cr_reset_28c91(
            this as *mut __Cr___optional_destruct_base_85709<MemoryAnalyzer>,
        );
        __optional_storage_base_MemoryAnalyzer::__construct_PipelineData_ptr_845e(
            this as *mut __optional_storage_base_MemoryAnalyzer,
            *__args,
            *__args_2,
            __args_3,
            *__args_4,
            *__args_5,
        );
        __optional_storage_base_MemoryAnalyzer::__Cr___get_724cd(this as *mut __optional_storage_base_MemoryAnalyzer)
    }
}

impl __Cr_optional_695cf<PipelineData, __optional_move_base_PipelineData_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ff6c3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<PipelineData, __optional_move_base_PipelineData_0>::__Cr_dtor_a61d2(
            this as *mut __Cr___optional_move_assign_base_a32dd<PipelineData, __optional_move_base_PipelineData_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_ZoneStats_ptr_4c2c(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
        __args_2: *mut TurboshaftPipelineKind,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut OptimizedCompilationInfo,
        __args_5: *mut AssemblerOptions,
        __args_6: *mut i32,
    ) -> *mut PipelineData {
        __Cr___optional_destruct_base_85709::<PipelineData>::__Cr_reset_d5c5d(
            this as *mut __Cr___optional_destruct_base_85709<PipelineData>,
        );
        __optional_storage_base_PipelineData::__construct_ZoneStats_ptr_b092(
            this as *mut __optional_storage_base_PipelineData,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            __args_5,
            *__args_6,
        );
        __optional_storage_base_PipelineData::__Cr___get_724cd(this as *mut __optional_storage_base_PipelineData)
    }
}

impl __Cr_optional_695cf<CodegenComponent, __optional_move_base_CodegenComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dc9bd(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CodegenComponent, __optional_move_base_CodegenComponent_0>::__Cr_dtor_6e4be(this as *mut __Cr___optional_move_assign_base_a32dd<CodegenComponent, __optional_move_base_CodegenComponent_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_ZoneStats_ptr_ref_0_ZoneStats_ptr_ref_467_94d76(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
    ) -> *mut CodegenComponent {
        __Cr___optional_destruct_base_85709::<CodegenComponent>::__Cr_reset_6dba0(
            this as *mut __Cr___optional_destruct_base_85709<CodegenComponent>,
        );
        __optional_storage_base_CodegenComponent::__Cr___construct_ZoneStats_ptr_ref_ZoneStats_ptr_ref_163_f373b(
            this as *mut __optional_storage_base_CodegenComponent,
            *__args,
        );
        __optional_storage_base_CodegenComponent::__Cr___get_724cd(
            this as *mut __optional_storage_base_CodegenComponent,
        )
    }
}

impl __Cr_optional_695cf<GraphComponent, __optional_move_base_GraphComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d0b13(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<GraphComponent, __optional_move_base_GraphComponent_0>::__Cr_dtor_917cb(this as *mut __Cr___optional_move_assign_base_a32dd<GraphComponent, __optional_move_base_GraphComponent_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_ZoneStats_ptr_ref_0_ZoneStats_ptr_ref_467_0d5bc(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
    ) -> *mut GraphComponent {
        __Cr___optional_destruct_base_85709::<GraphComponent>::__Cr_reset_cd80f(
            this as *mut __Cr___optional_destruct_base_85709<GraphComponent>,
        );
        __optional_storage_base_GraphComponent::__Cr___construct_ZoneStats_ptr_ref_ZoneStats_ptr_ref_163_2ba01(
            this as *mut __optional_storage_base_GraphComponent,
            *__args,
        );
        __optional_storage_base_GraphComponent::__Cr___get_724cd(this as *mut __optional_storage_base_GraphComponent)
    }

    #[inline]
    pub unsafe fn emplace_ZoneWithName_graph_zone_0(this: *mut Self, __args: *mut ZoneWithName) -> *mut GraphComponent {
        __Cr___optional_destruct_base_85709::<GraphComponent>::__Cr_reset_cd80f(
            this as *mut __Cr___optional_destruct_base_85709<GraphComponent>,
        );
        __optional_storage_base_GraphComponent::__construct_ZoneWithName_graph_zone(
            this as *mut __optional_storage_base_GraphComponent,
            __args,
        );
        __optional_storage_base_GraphComponent::__Cr___get_724cd(this as *mut __optional_storage_base_GraphComponent)
    }
}

impl __Cr_optional_695cf<InstructionComponent, __optional_move_base_InstructionComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_52165(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<InstructionComponent, __optional_move_base_InstructionComponent_0>::__Cr_dtor_304ad(this as *mut __Cr___optional_move_assign_base_a32dd<InstructionComponent, __optional_move_base_InstructionComponent_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_ZoneStats_ptr_0_ZoneStats_ptr_ref_467_970ab(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
    ) -> *mut InstructionComponent {
        __Cr___optional_destruct_base_85709::<InstructionComponent>::__Cr_reset_f4c28(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_InstructionComponent::__Cr___construct_ZoneStats_ptr_ZoneStats_ptr_ref_163_4d092(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_InstructionComponent::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<RegisterComponent, __optional_move_base_RegisterComponent_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5b5d6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<RegisterComponent, __optional_move_base_RegisterComponent_0>::__Cr_dtor_dc7c3(this as *mut __Cr___optional_move_assign_base_a32dd<RegisterComponent, __optional_move_base_RegisterComponent_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_ZoneStats_ptr_0_ZoneStats_ptr_ref_467_fbcd8(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
    ) -> *mut RegisterComponent {
        __Cr___optional_destruct_base_85709::<RegisterComponent>::__Cr_reset_84e62(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_RegisterComponent::__Cr___construct_ZoneStats_ptr_ZoneStats_ptr_ref_163_3598a(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_RegisterComponent::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2dc39(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::__Cr_dtor_469fe(this as *mut __Cr___optional_move_assign_base_a32dd<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_0720c(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_ContextScope>::__Cr_reset_da399(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_99cc(
        this: *mut Self,
        __args: *mut *mut BytecodeGenerator,
        __args_2: *mut *mut Scope,
        __args_3: *mut Register,
    ) -> *mut BytecodeGenerator_ContextScope {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_ContextScope>::__Cr_reset_da399(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ContextScope::__construct_43de(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_ContextScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_11a50(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::__Cr_dtor_7436e(this as *mut __Cr___optional_move_assign_base_a32dd<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_638e9(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_CurrentScope>::__Cr_reset_9123c(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_4bc7(
        this: *mut Self,
        __args: *mut *mut BytecodeGenerator,
        __args_2: *mut *mut Scope,
    ) -> *mut BytecodeGenerator_CurrentScope {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_CurrentScope>::__Cr_reset_9123c(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CurrentScope::__construct_8318(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_CurrentScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<BytecodeGenerator_HoleCheckElisionScope, __optional_move_base_HoleCheckElisionScope_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            BytecodeGenerator_HoleCheckElisionScope,
            __optional_move_base_HoleCheckElisionScope_0,
        >,
    ) {
        __Cr_optional_695cf::<BytecodeGenerator_HoleCheckElisionScope, __optional_move_base_HoleCheckElisionScope_0>::__Cr_dtor_d919b(this)
    }
}

impl __Cr_optional_695cf<BytecodeGenerator_HoleCheckElisionScope, __optional_move_base_HoleCheckElisionScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d919b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            BytecodeGenerator_HoleCheckElisionScope,
            __optional_move_base_HoleCheckElisionScope_0,
        >::__Cr_dtor_47c6b(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                BytecodeGenerator_HoleCheckElisionScope,
                __optional_move_base_HoleCheckElisionScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_BytecodeGenerator_ptr_0(
        this: *mut Self,
        __args: *mut *mut BytecodeGenerator,
    ) -> *mut BytecodeGenerator_HoleCheckElisionScope {
        __Cr___optional_destruct_base_85709::<BytecodeGenerator_HoleCheckElisionScope>::__Cr_reset_5a36f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_HoleCheckElisionScope::__construct_BytecodeGenerator_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_HoleCheckElisionScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0>,
    ) {
        __Cr_optional_695cf::<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0>::__Cr_dtor_df201(this)
    }
}

impl __Cr_optional_695cf<MaglevGraphLabellerScope, __optional_move_base_MaglevGraphLabellerScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_df201(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            MaglevGraphLabellerScope,
            __optional_move_base_MaglevGraphLabellerScope_0,
        >::__Cr_dtor_8fb6d(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                MaglevGraphLabellerScope,
                __optional_move_base_MaglevGraphLabellerScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_MaglevGraphLabeller_ptr_0(
        this: *mut Self,
        __args: *mut *mut MaglevGraphLabeller,
    ) -> *mut MaglevGraphLabellerScope {
        __Cr___optional_destruct_base_85709::<MaglevGraphLabellerScope>::__Cr_reset_eaa61(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_MaglevGraphLabellerScope::__construct_MaglevGraphLabeller_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_MaglevGraphLabellerScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>) {
        __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_dtor_0409d(this)
    }
}

impl __Cr_optional_695cf<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0409d(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_dtor_a75c3(this as *mut __Cr___optional_move_assign_base_a32dd<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>);
    }

    #[inline]
    pub unsafe fn ctor_LoopInfo_0(this: *mut Self, __v: *mut MaglevLoopPeeler_LoopInfo) {
        __Cr___optional_move_assign_base_a32dd::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::ctor_in_place_t_LoopInfo_ref(this as *mut __Cr___optional_move_assign_base_a32dd<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_PendingSplice_15152 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_PendingSplice_15152) {
        __Cr_optional_PendingSplice_15152::__Cr_dtor_c5995(this)
    }
}

impl rt::Destroy for optional_Label {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Label) { optional_Label::__Cr_dtor_b129f(this) }
}

impl optional_Label {
    #[inline]
    pub unsafe fn __Cr_dtor_b129f(this: *mut Self) {
        __optional_move_assign_base_Label_0::__Cr_dtor_a2132(this as *mut __optional_move_assign_base_Label_0);
    }

    #[inline]
    pub unsafe fn emplace_97b4(
        this: *mut Self,
        __args: *mut *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: *const i32,
    ) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Label_0::__Cr_reset_c21af(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Label::__construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_Label::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_5bd5(
        this: *mut Self,
        __args: *mut *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: *const i32,
        __args_3: *mut std__initializer_list_Variable_ptr_efc17,
    ) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Label_0::__Cr_reset_c21af(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Label::__construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_initializ(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_Label::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_d9cf(
        this: *mut Self,
        __args: *mut SubgraphBase_3fd1_LabelForTrackingInterpreterFrameState,
    ) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Label_0::__Cr_reset_c21af(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Label::__construct_5375(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_Label::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>,
    ) {
        __Cr_optional_695cf::<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>::__Cr_dtor_495cd(
            this,
        )
    }
}

impl __Cr_optional_695cf<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_495cd(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>::__Cr_dtor_b982c(this as *mut __Cr___optional_move_assign_base_a32dd<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_Counters_ptr_ref_0(
        this: *mut Self,
        __args: *mut *mut Counters,
    ) -> *mut CompileLazyTimingScope {
        __Cr___optional_destruct_base_85709::<CompileLazyTimingScope>::__Cr_reset_f6081(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CompileLazyTimingScope::__construct_Counters_ptr_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_CompileLazyTimingScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0>,
    ) {
        __Cr_optional_695cf::<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0>::__Cr_dtor_05b82(this)
    }
}

impl __Cr_optional_695cf<LiftoffCompiler_TraceFunctionExit, __optional_move_base_TraceFunctionExit_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_05b82(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            LiftoffCompiler_TraceFunctionExit,
            __optional_move_base_TraceFunctionExit_0,
        >::__Cr_dtor_7fff1(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                LiftoffCompiler_TraceFunctionExit,
                __optional_move_base_TraceFunctionExit_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_5100(
        this: *mut Self,
        __args: *mut *mut LiftoffCompiler,
        __args_2: *mut *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler,
    ) -> *mut LiftoffCompiler_TraceFunctionExit {
        __Cr___optional_destruct_base_85709::<LiftoffCompiler_TraceFunctionExit>::__Cr_reset_81237(
            this as *mut __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit>,
        );
        __optional_storage_base_TraceFunctionExit::__construct_8be0(
            this as *mut __optional_storage_base_TraceFunctionExit,
            *__args,
            *__args_2,
        );
        __optional_storage_base_TraceFunctionExit::__Cr___get_724cd(
            this as *mut __optional_storage_base_TraceFunctionExit,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<CompilationEnv, __optional_move_base_CompilationEnv_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<CompilationEnv, __optional_move_base_CompilationEnv_0>) {
        __Cr_optional_695cf::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_dtor_7818b(this)
    }
}

impl __Cr_optional_695cf<CompilationEnv, __optional_move_base_CompilationEnv_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7818b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_dtor_278f6(this as *mut __Cr___optional_move_assign_base_a32dd<CompilationEnv, __optional_move_base_CompilationEnv_0>);
    }

    #[inline]
    pub unsafe fn emplace_CompilationEnv_0(this: *mut Self, __args: *mut CompilationEnv) -> *mut CompilationEnv {
        __Cr___optional_destruct_base_85709::<CompilationEnv>::__Cr_reset_65bb6(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CompilationEnv::__construct_CompilationEnv(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_CompilationEnv::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<BodyGen_GeneratorRecursionScope, __optional_move_base_GeneratorRecursionScope_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<BodyGen_GeneratorRecursionScope, __optional_move_base_GeneratorRecursionScope_0>,
    ) {
        __Cr_optional_695cf::<BodyGen_GeneratorRecursionScope, __optional_move_base_GeneratorRecursionScope_0>::__Cr_dtor_7a0be(this)
    }
}

impl __Cr_optional_695cf<BodyGen_GeneratorRecursionScope, __optional_move_base_GeneratorRecursionScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7a0be(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            BodyGen_GeneratorRecursionScope,
            __optional_move_base_GeneratorRecursionScope_0,
        >::__Cr_dtor_514be(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                BodyGen_GeneratorRecursionScope,
                __optional_move_base_GeneratorRecursionScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_BodyGen_ptr_0(
        this: *mut Self,
        __args: *mut *mut BodyGen,
    ) -> *mut BodyGen_GeneratorRecursionScope {
        __Cr___optional_destruct_base_85709::<BodyGen_GeneratorRecursionScope>::__Cr_reset_b25fe(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_GeneratorRecursionScope::__construct_BodyGen_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_GeneratorRecursionScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<String16, __optional_move_base_String16_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(this)
    }
}

impl __Cr_optional_695cf<String16, __optional_move_base_String16_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_62a34(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<String16, __optional_move_base_String16_0>::__Cr_dtor_7b940(
            this as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_String16_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<String16, __optional_move_base_String16_0>::ctor___optional_move_assign_base_String16_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_String16_ref_389_4c403(this: *mut Self, __v: *const String16) {
        __Cr___optional_move_assign_base_a32dd::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_7c230(this as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_String16_ref_389_92b0b(this: *mut Self, __v: *mut String16) {
        __Cr___optional_move_assign_base_a32dd::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_1163d(this as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_String16_0(this: *mut Self, __v: *mut String16) {
        __Cr___optional_move_assign_base_a32dd::<String16, __optional_move_base_String16_0>::__Cr_ctor_in_place_t_String16_ref_6dea0(this as *mut __Cr___optional_move_assign_base_a32dd<String16, __optional_move_base_String16_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_String16_ref_0_String16_ref_444_cf981(
        this: *mut Self,
        __v: *const String16,
    ) -> *mut Self {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                __optional_storage_base_String16::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_String16::__Cr___construct_String16_ref_String16_ref_163_114b3(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_String16_ref_0_String16_ref_444_0b2b8(
        this: *mut Self,
        __v: *mut String16,
    ) -> *mut Self {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                __optional_storage_base_String16::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_String16::__Cr___construct_String16_ref_String16_ref_163_bd1d6(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_String16_0(this: *mut Self, __v: *mut String16) -> *mut Self {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                __optional_storage_base_String16::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_String16::__construct_String16(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_value_or_i8_array_ref_i8_array_ref_const_557_8a477(
        ret: *mut String16,
        this: *const Self,
        __v: *const [i8; 1],
    ) {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_ctor_String16_ref_58ce5(
                ret,
                __optional_storage_base_String16::__Cr___get_const_24041(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::ctor_i8_ptr(ret, __v as *const i8);
        }
    }

    #[inline]
    pub unsafe fn value_or_i8_ptr_ref(ret: *mut String16, this: *const Self, __v: *mut *const i8) {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_ctor_String16_ref_58ce5(
                ret,
                __optional_storage_base_String16::__Cr___get_const_24041(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::ctor_i8_ptr(ret, *__v);
        }
    }

    #[inline]
    pub unsafe fn value_or_String16_ref(ret: *mut String16, this: *const Self, __v: *const String16) {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_ctor_String16_ref_58ce5(
                ret,
                __optional_storage_base_String16::__Cr___get_const_24041(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::v8_inspector_ctor_String16_ref_58ce5(ret, __v);
        }
    }

    #[inline]
    pub unsafe fn value_or_String16(ret: *mut String16, this: *const Self, __v: *mut String16) {
        if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            String16::v8_inspector_ctor_String16_ref_58ce5(
                ret,
                __optional_storage_base_String16::__Cr___get_const_24041(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::v8_inspector_ctor_String16_ref_63135(ret, __v);
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<Binary, __optional_move_base_Binary_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<Binary, __optional_move_base_Binary_0>) {
        __Cr_optional_695cf::<Binary, __optional_move_base_Binary_0>::__Cr_dtor_e4732(this)
    }
}

impl __Cr_optional_695cf<Binary, __optional_move_base_Binary_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e4732(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Binary, __optional_move_base_Binary_0>::__Cr_dtor_a9f26(
            this as *mut __Cr___optional_move_assign_base_a32dd<Binary, __optional_move_base_Binary_0>,
        );
    }

    #[inline]
    pub unsafe fn op_assign_Binary_0(this: *mut Self, __v: *mut Binary) -> *mut Self {
        if __optional_storage_base_Binary::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            Binary::protocol_op_assign_Binary_ref_60f47(
                __optional_storage_base_Binary::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Binary::__construct_Binary(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl __Cr_optional_15d95<bool> {
    #[inline]
    pub unsafe fn __Cr_new_0dd15() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<bool>::__Cr_new_e1d08() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_a7b26(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<bool>::__Cr_new_e1d08() }
    }

    #[inline]
    pub unsafe fn new_bool_ptr_ref_0(__v: *const bool) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<bool>::new_in_place_t_bool_ptr_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_0_i32_ref_389_0bb8a(__v: i32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<bool>::__Cr_new_in_place_t_i32_ref_49dec(in_place, __v) }
    }

    #[inline]
    pub unsafe fn op_assign_FlagValue_bool_ref_0(this: *mut Self, __v: FlagValue<bool>) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_bool::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) = __v.to_bool();
        } else {
            __optional_storage_base_bool::__construct_FlagValue_bool_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_799e1(this: *mut Self) -> *mut bool {
        __Cr___optional_destruct_base_48189::<bool>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_bool::__Cr___construct_163_9b34f(&raw mut (*this).base.base.base.base.base);
        __optional_storage_base_bool::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<MetricRecorder_GCCycle> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_move_assign_base_0df29::<MetricRecorder_GCCycle>::ctor(
            this as *mut __Cr___optional_move_assign_base_0df29<MetricRecorder_GCCycle>,
        );
    }

    #[inline]
    pub unsafe fn op_assign_GCCycle_ref_0(this: *mut Self, __v: *const MetricRecorder_GCCycle) -> *mut Self {
        if __optional_storage_base_GCCycle::__Cr_has_value_const_8f61d(this as *const __optional_storage_base_GCCycle) {
            *__optional_storage_base_GCCycle::__Cr___get_96e0b(this as *mut __optional_storage_base_GCCycle) = *__v;
        } else {
            __optional_storage_base_GCCycle::__construct_GCCycle_ref(this as *mut __optional_storage_base_GCCycle, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_value_const_bc41a(this: *const Self) -> *const MetricRecorder_GCCycle {
        if !__optional_storage_base_GCCycle::__Cr_has_value_const_8f61d(this as *const __optional_storage_base_GCCycle)
        {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_GCCycle::__Cr___get_const_c6d5b(this as *const __optional_storage_base_GCCycle)
    }
}

impl __Cr_optional_15d95<f64> {
    #[inline]
    pub unsafe fn __Cr_new_b53cd() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<f64>::__Cr_new_a99fa() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_d2055(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<f64>::__Cr_new_a99fa() }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_0_i32_ref_389_6a983(__v: i32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<f64>::__Cr_new_in_place_t_i32_ref_f645f(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_i32_0_i32_ref_444_4b854(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_f64::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) = __v as f64;
        } else {
            __optional_storage_base_f64::__Cr___construct_i32_i32_ref_163_b2af1(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_u32_ref_const(this: *const Self, __v: *const u32) -> f64 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_f64::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }

    #[inline]
    pub unsafe fn value_or_i32(this: *mut Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_f64::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }
}

impl __Cr_optional_15d95<f32> {
    #[inline]
    pub unsafe fn __Cr_new_53b3e() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<f32>::__Cr_new_47345() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_29bda(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<f32>::__Cr_new_47345() }
    }
}

impl __Cr_optional_15d95<isize> {
    #[inline]
    pub unsafe fn __Cr_new_9baca() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<isize>::__Cr_new_ebaa7() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_8a05a(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<isize>::__Cr_new_ebaa7() }
    }

    #[inline]
    pub unsafe fn __Cr_value_or_i32_i32_ref_const_557_6853c(this: *const Self, __v: *mut i32) -> isize {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_isize::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as isize
        }
    }
}

impl optional_WriteBarrierPromise {
    #[inline]
    pub unsafe fn __Cr_new_5e949() -> Self {
        Self {
            base: __optional_move_assign_base_WriteBarrierPromise_0::__Cr_new_8b19d(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_WriteBarrierPromise_0(
        this: *mut Self,
        __args: *mut InstructionStream_WriteBarrierPromise,
    ) -> *mut InstructionStream_WriteBarrierPromise {
        __Cr___optional_destruct_base_48189::<InstructionStream_WriteBarrierPromise>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_WriteBarrierPromise::__Cr___construct_T_163_bb325(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_WriteBarrierPromise::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_0bb93(this: *mut Self) -> *mut InstructionStream_WriteBarrierPromise {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_WriteBarrierPromise::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_string_ref_861b4(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_string_0::__Cr_ctor___optional_move_assign_base_string_0_ref_606a6(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_0_string_ref_444_a15a3(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_string::__Cr___construct_string_string_ref_163_52ee5(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e> {
    #[inline]
    pub unsafe fn ctor_optional_ZoneVector_pair_Variable_OpIndex_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>::ctor___optional_move_assign_base_6b0c_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>, p1 as *mut __Cr___optional_move_assign_base_a32dd<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>);
    }

    #[inline]
    pub unsafe fn emplace_efc5(
        this: *mut Self,
        __args: *mut ZoneVector_pair_Variable_OpIndex,
    ) -> *mut ZoneVector_pair_Variable_OpIndex {
        __Cr___optional_destruct_base_85709::<ZoneVector_pair_Variable_OpIndex>::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_pair_Variable_OpIndex::__construct_4cf6(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_ZoneVector_pair_Variable_OpIndex::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl __Cr_optional_PendingSplice_15152 {
    #[inline]
    pub unsafe fn ctor_optional_PendingSplice_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_PendingSplice_0_255c0::ctor___optional_move_assign_base_PendingSplice_0_ref(
            this as *mut __Cr___optional_move_assign_base_PendingSplice_0_255c0,
            p1 as *mut __Cr___optional_move_assign_base_PendingSplice_0_255c0,
        );
    }

    #[inline]
    pub unsafe fn op_assign_optional_PendingSplice_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_PendingSplice_0_255c0::op_assign___optional_move_assign_base_PendingSplice_0_ref(this as *mut __Cr___optional_move_assign_base_PendingSplice_0_255c0, p1 as *mut __Cr___optional_move_assign_base_PendingSplice_0_255c0);
        this
    }

    #[inline]
    pub unsafe fn op_assign_PendingSplice_0(
        this: *mut Self,
        __v: *mut MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    ) -> *mut Self {
        if __Cr___optional_storage_base_PendingSplice_a3966::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            MaglevReducer_PendingSplice::<MaglevGraphOptimizer>::op_assign(
                __Cr___optional_storage_base_PendingSplice_a3966::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __Cr___optional_storage_base_PendingSplice_a3966::__construct_PendingSplice(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_ZoneList_bool {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_9c70a(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_ZoneList_bool_0::__Cr_new_7325d(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_emplace_i32_Zone_ptr_ref_0_i32_ref_Zone_ptr_ref_467_56380(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut Zone,
    ) -> *mut ZoneList<bool> {
        __Cr___optional_destruct_base_48189::<ZoneList<bool>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_ZoneList_bool::__Cr___construct_i32_Zone_ptr_ref_i32_ref_Zone_ptr_ref_163_4bc88(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_ZoneList_bool::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>> {
    #[inline]
    pub unsafe fn new_in_place_t_0(p1: in_place_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::new_in_place_t(in_place) }
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_6147a(this: *mut Self) -> *mut internal_PerThreadAssertScopeEmpty_a2f5d<false> {
        __Cr___optional_destruct_base_48189::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DisallowGarbageCollection::__Cr___construct_163_c7b76(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_DisallowGarbageCollection::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<*const CompilationDependency> {
    #[inline]
    pub unsafe fn new_FieldConstnessDependency_ptr_0(__v: *mut FieldConstnessDependency) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const CompilationDependency>::new_in_place_t_FieldConstnessDependency_ptr_ref(in_place, __v) }
    }
}

impl __Cr_optional_15d95<*const Operator> {
    #[inline]
    pub unsafe fn new_efa5(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_84936(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_6555(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::__Cr_new_in_place_t_StorePairkCompressedPointerkCompress_f8367(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_f23c(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedNo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_f23c_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator_ptr_ref(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedPo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_877f(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkTaggedSi(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_0609(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedPointerkWord32No(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_f271(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedNoWri(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_553c(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkCompressedPoint(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_51ca(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedNoWriteBa(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_5845(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedPointerNo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_b8ef(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkTaggedSignedNoW(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_6571(
        __v: *const MachineOperatorGlobalCache_StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkCompressedkWord32NoWriteBa(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_5e2d(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedNo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_9afc(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkCompressedPo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_1a9e(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedNoWrit(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_7bce(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedPointe(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_de15(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkTaggedSigned(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_a745(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedPointerkWord32NoWrit(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_a67f(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedNoW(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_3801(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkCompressedPoi(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_6cb4(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedNoWrite(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_2cd1(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedPointer(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_d73b(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkTaggedSignedN(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_181e(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedSignedkWord32NoWrite(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_08e9(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedNoWriteBa(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_d03f(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkCompressedPointerNo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_f0b5(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedNoWriteBarrie(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_ac94(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedPointerNoWrit(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_d8c0(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkTaggedSignedNoWrite(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_fd6b(
        __v: *const MachineOperatorGlobalCache_StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkTaggedkWord32NoWriteBarrie(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_3ec4(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedNoWriteBa(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_966f(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kCompressedPointerNo(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_f895(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedNoWriteBarrie(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_e369(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedPointerNoWrit(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_2ff1(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kTaggedSignedNoWrite(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_c75f(
        __v: *const MachineOperatorGlobalCache_StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord32kWord32NoWriteBarrie(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_368b(
        __v: *const MachineOperatorGlobalCache_StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const Operator>::new_in_place_t_StorePairkWord64kWord64NoWriteBarrie(in_place, __v) }
    }
}

impl __Cr_optional_15d95<i32> {
    #[inline]
    pub unsafe fn __Cr_new_u32_0_u32_ref_389_9bf4e(__v: u32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<i32>::__Cr_new_in_place_t_u32_ref_f2ad9(in_place, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn ctor_UCollationResult_0(this: *mut Self, __v: *mut __Cr_optional_15d95<i32>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<i32>::__Cr_new_3f259();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_move_assign_base_0df29<i32>, base.base.base.base.base.__engaged_)
                + size_of::<bool>(),
        );
        __Cr___optional_storage_base_Type_ba89e::__construct_from_optional_UCollationResult(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl __Cr_optional_15d95<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn new_usize_ref_0(__v: usize) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<__Cr_optional_15d95<usize>>::__Cr_new_in_place_t_usize_ref_82996(in_place, __v) }
    }
}

impl __Cr_optional_15d95<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_f910e(__v: Disambiguation_Value) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<temporal_rs_Disambiguation>::__Cr_new_in_place_t_Value_ref_07439(in_place, __v) }
    }
}

impl __Cr_optional_15d95<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_beb3d(__v: DisplayCalendar_Value) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<temporal_rs_DisplayCalendar>::__Cr_new_in_place_t_Value_ref_5c635(in_place, __v) }
    }
}

impl __Cr_optional_15d95<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_ce728(__v: DisplayOffset_Value) -> Self {
        Self {
            base:
                __Cr___optional_move_assign_base_0df29::<temporal_rs_DisplayOffset>::__Cr_new_in_place_t_Value_ref_bc777(
                    in_place, __v,
                ),
        }
    }
}

impl __Cr_optional_15d95<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_ab168(__v: DisplayTimeZone_Value) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<temporal_rs_DisplayTimeZone>::__Cr_new_in_place_t_Value_ref_eb64c(in_place, __v) }
    }
}

impl __Cr_optional_15d95<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_05384(__v: OffsetDisambiguation_Value) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<temporal_rs_OffsetDisambiguation>::__Cr_new_in_place_t_Value_ref_15930(in_place, __v) }
    }
}

impl __Cr_optional_15d95<temporal_rs_Unit> {
    #[inline]
    pub unsafe fn __Cr_new_Value_0_Value_ref_389_9cbf1(__v: Unit_Value) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<temporal_rs_Unit>::__Cr_new_in_place_t_Value_ref_4de84(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_15d95<u32> {
    #[inline]
    pub unsafe fn __Cr_new_i32_0_i32_ref_389_74928(__v: i32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u32>::__Cr_new_in_place_t_i32_ref_388ed(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_0_usize_ref_389_f7184(__v: usize) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u32>::__Cr_new_in_place_t_usize_ref_54e26(in_place, __v) }
    }

    /// LWG2756: conditionally explicit conversion from const optional<_Up>&
    #[inline]
    pub unsafe fn ctor_Unit_0(this: *mut Self, __v: *const __Cr_optional_15d95<temporal_rs_Unit>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<u32>::__Cr_new_ffd57();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_move_assign_base_0df29<u32>, base.base.base.base.base.__engaged_)
                + size_of::<bool>(),
        );
        __optional_storage_base_Value::__construct_from_optional_Unit_ref(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_i32_0_i32_ref_444_fd6fc(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_Value::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) = __v as u32;
        } else {
            __optional_storage_base_Value::__Cr___construct_i32_i32_ref_163_13e32(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_value_or_i32_i32_ref_const_557_e55d9(this: *const Self, __v: *mut i32) -> u32 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_Value::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as u32
        }
    }
}

impl __Cr_optional_15d95<usize> {
    #[inline]
    pub unsafe fn new_f64_0(__v: f64) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::new_in_place_t_f64_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_isize_0(__v: isize) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::new_in_place_t_isize_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_0_u32_ref_389_bdabc(__v: u32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::__Cr_new_in_place_t_u32_ref_86bde(in_place, __v) }
    }

    #[inline]
    pub unsafe fn ctor_u32_0(this: *mut Self, __v: *mut __Cr_optional_15d95<u32>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<usize>::__Cr_new_c2399();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_move_assign_base_0df29<usize>, base.base.base.base.base.__engaged_)
                + size_of::<bool>(),
        );
        __optional_storage_base_ElementOfImplCorpusType::__construct_from_optional_u32(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_i32_0_i32_ref_444_4389a(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_ElementOfImplCorpusType::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as usize;
        } else {
            __optional_storage_base_ElementOfImplCorpusType::__Cr___construct_i32_i32_ref_163_4bb84(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_usize_ref(this: *const Self, __v: *const usize) -> usize {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_ElementOfImplCorpusType::__Cr___get_const_c6d5b(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn __Cr_value_or_i32_i32_ref_const_557_45101(this: *const Self, __v: *mut i32) -> usize {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_ElementOfImplCorpusType::__Cr___get_const_c6d5b(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as usize
        }
    }
}

impl __Cr_optional_695cf<base_FunctionRef_fn_4e4b8, __Cr___optional_move_base_FunctionRef_fn_1_ff5f8> {
    #[inline]
    pub unsafe fn __Cr_new_Lambda_ref_0_Lambda_ref_389_42c03(
        __v: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                base_FunctionRef_fn_4e4b8,
                __Cr___optional_move_base_FunctionRef_fn_1_ff5f8,
            >::__Cr_new_in_place_t_Lambda_ref_42c06(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr_optional_695cf<base_FunctionRef_fn_84929, __Cr___optional_move_base_FunctionRef_fn_1_d0d90> {
    #[inline]
    pub unsafe fn __Cr_new_Lambda_ref_0_Lambda_ref_389_d4621(
        __v: *mut MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                base_FunctionRef_fn_84929,
                __Cr___optional_move_base_FunctionRef_fn_1_d0d90,
            >::__Cr_new_in_place_t_Lambda_ref_7284c(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr_optional_15d95<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_Handle_Map_ref_0(__v: Handle<Map>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<DirectHandle<Map>>::new_in_place_t_Handle_Map_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_15d95<MaybeDirectHandle<JSArray>> {
    #[inline]
    pub unsafe fn new_DirectHandle_JSArray_0(__v: DirectHandle<JSArray>) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<MaybeDirectHandle<JSArray>>::new_in_place_t_DirectHandle_JSArray_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_Handle_JSArray_0(__v: Handle<JSArray>) -> Self {
        Self {
            base:
                __Cr___optional_move_assign_base_0df29::<MaybeDirectHandle<JSArray>>::new_in_place_t_Handle_JSArray_ref(
                    in_place, __v,
                ),
        }
    }
}

impl __Cr_optional_15d95<MaybeDirectHandle<String_>> {
    #[inline]
    pub unsafe fn new_MaybeHandle_String__0(__v: MaybeHandle<String_>) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<MaybeDirectHandle<String_>>::new_in_place_t_MaybeHandle_String__ref(in_place, __v) }
    }
}

impl __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0> {
    #[inline]
    pub unsafe fn new_FlatContent_0(__v: *mut String__FlatContent) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<String__FlatContent, __optional_move_base_FlatContent_0>::new_in_place_t_FlatContent_ref(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl optional_cd02 {
    #[inline]
    pub unsafe fn new_Tagged_GlobalDictionary_0(__v: internal_Tagged_c3d49<GlobalDictionary>) -> Self {
        Self { base: __optional_move_assign_base_5a20::new_in_place_t_Tagged_GlobalDictionary_ref(in_place, __v) }
    }
}

impl __Cr_optional_15d95<*mut VariableProxy> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_0(__v: *mut *mut rt::c_void) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<*mut VariableProxy>::new_in_place_t_mutrtcvoid_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0> {
    #[inline]
    pub unsafe fn ctor_ElementAccessInfo_0(this: *mut Self, __v: *mut ElementAccessInfo) {
        __Cr___optional_move_assign_base_a32dd::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::ctor_in_place_t_ElementAccessInfo_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>, in_place, __v);
    }
}

impl __Cr_optional_15d95<Type> {
    #[inline]
    pub unsafe fn new_Float64Type_0(__v: *mut FloatType<64>) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<Type>::new_in_place_t_Float64Type_ref(in_place, __v) }
    }
}

impl __Cr_optional_15d95<*mut ValueNode> {
    #[inline]
    pub unsafe fn new_Float64Constant_ptr_0(__v: *mut Float64Constant) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<*mut ValueNode>::new_in_place_t_Float64Constant_ptr_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_15d95<ValueType> {
    #[inline]
    pub unsafe fn new_IndependentHeapType_ref_0(__v: IndependentHeapType) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<ValueType>::new_in_place_t_IndependentHeapType_ref(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IndependentValueType_ref_0(__v: IndependentValueType) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<ValueType>::new_in_place_t_IndependentValueType_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_695cf<BasicBlockRef, __optional_move_base_BasicBlockRef_0> {
    #[inline]
    pub unsafe fn ctor_BasicBlockRef_ptr_ref_0(this: *mut Self, __v: *mut BasicBlockRef) {
        __Cr___optional_move_assign_base_a32dd::<BasicBlockRef, __optional_move_base_BasicBlockRef_0>::ctor_in_place_t_BasicBlockRef_ptr_ref(this as *mut __Cr___optional_move_assign_base_a32dd<BasicBlockRef, __optional_move_base_BasicBlockRef_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_value_const_3bc89(this: *const Self) -> *const BasicBlockRef {
        if !__optional_storage_base_BasicBlockRef::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_BasicBlockRef::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<ModuleWireBytes> {
    #[inline]
    pub unsafe fn new_span_const_u8_0(__v: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<ModuleWireBytes>::new_in_place_t_span_const_u8_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_15d95<__Cr_optional_15d95<u32>> {
    #[inline]
    pub unsafe fn ctor_optional_Unit_0(
        this: *mut Self,
        __v: *const __Cr_optional_15d95<__Cr_optional_15d95<temporal_rs_Unit>>,
    ) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<__Cr_optional_15d95<u32>>::__Cr_new_7d047();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(
                __Cr___optional_move_assign_base_0df29<__Cr_optional_15d95<u32>>,
                base.base.base.base.base.__engaged_
            ) + size_of::<bool>(),
        );
        __optional_storage_base_optional_Value::__construct_from_optional_optional_Unit_ref(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl __Cr_optional_15d95<OpIndex> {
    #[inline]
    pub unsafe fn ctor_V_Word32_0(this: *mut Self, __v: *mut optional_V_Word32) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<OpIndex>::__Cr_new_7d047();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_move_assign_base_0df29<OpIndex>, base.base.base.base.base.__engaged_)
                + size_of::<bool>(),
        );
        __optional_storage_base_OpIndex::__construct_from_optional_V_Word32(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl optional_209d {
    #[inline]
    pub unsafe fn op_assign_ec2f(this: *mut Self, __v: *mut pair<MaybeObjectHandle, MaybeObjectHandle>) -> *mut Self {
        if __optional_storage_base_da23::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base) {
            pair::<MaybeObjectHandle, MaybeObjectHandle>::__Cr_op_assign_T_a1b69(
                __optional_storage_base_da23::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_da23::__Cr___construct_T_163_713a5(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_string_view {
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_0_string_ref_444_5effc(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base)
        {
            *__optional_storage_base_string_view::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                <basic_string<i8>>::to_string_view(__v);
        } else {
            __optional_storage_base_string_view::__Cr___construct_string_ref_string_ref_163_be238(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<__Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn op_assign_tuple_ref_0(this: *mut Self, __v: *mut __Cr_tuple_ae173) -> *mut Self {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __optional_storage_base_tuple::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<tuple_V_Object_V_Word32_V_Word32, __optional_move_base_fe24> {
    #[inline]
    pub unsafe fn op_assign_ff83(this: *mut Self, __v: *mut tuple_V_Object_V_Word32_V_Word32) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            tuple_V_Object_V_Word32_V_Word32::op_assign_tuple_V_Object_V_Word32_V_Word32_ref(
                __optional_storage_base_tuple_V_Object_V_Word32_V_Word32::__Cr___get_96e0b(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_tuple_V_Object_V_Word32_V_Word32::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<u8> {
    #[inline]
    pub unsafe fn op_assign_i8_0(this: *mut Self, __v: i8) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_CollectionType::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                __v as u8;
        } else {
            __optional_storage_base_CollectionType::__construct_i8(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl __Cr_optional_15d95<FeedbackSource> {
    #[inline]
    pub unsafe fn op_assign_FeedbackSource_ref_0(this: *mut Self, __v: *const FeedbackSource) -> *mut Self {
        if __optional_storage_base_FeedbackSource::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            FeedbackSource::op_assign(
                __optional_storage_base_FeedbackSource::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_FeedbackSource::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl optional_FixedOpIndexSidetable_Liveness {
    #[inline]
    pub unsafe fn op_assign_FixedOpIndexSidetable_Liveness_0(
        this: *mut Self,
        __v: *mut FixedOpIndexSidetable<u8>,
    ) -> *mut Self {
        if __optional_storage_base_FixedOpIndexSidetable_Liveness::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            FixedOpIndexSidetable::<u8>::op_assign(
                __optional_storage_base_FixedOpIndexSidetable_Liveness::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_FixedOpIndexSidetable_Liveness::__construct_FixedOpIndexSidetable_Liveness(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<WasmCompilationUnit> {
    #[inline]
    pub unsafe fn op_assign_WasmCompilationUnit_ref_0(this: *mut Self, __v: *mut WasmCompilationUnit) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            WasmCompilationUnit::op_assign(
                __optional_storage_base_WasmCompilationUnit::__Cr___get_96e0b(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_WasmCompilationUnit::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<pair_Segment_CompactionResult, __optional_move_base_pair_Segment_CompactionResult_1> {
    #[inline]
    pub unsafe fn emplace_Segment_ref_813f(
        this: *mut Self,
        __args: *mut SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
        __args_2: *mut CompactibleExternalEntityTable_d881_CompactionResult,
    ) -> *mut pair_Segment_CompactionResult {
        __Cr___optional_destruct_base_48189::<pair_Segment_CompactionResult>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_pair_Segment_CompactionResult::__construct_Segment_ref_CompactionResult_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_pair_Segment_CompactionResult::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl __Cr_optional_695cf<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0> {
    #[inline]
    pub unsafe fn emplace_vector_pair_fn_void_ptr_ref_0(
        this: *mut Self,
        __args: *mut __Cr_vector_pair_fn_void_ptr_13e9a,
    ) -> *mut __Cr_vector_pair_fn_void_ptr_13e9a {
        __Cr___optional_destruct_base_85709::<__Cr_vector_pair_fn_void_ptr_13e9a>::__Cr_reset_54809(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_vector_pair_fn_void_ptr::__construct_vector_pair_fn_void_ptr_ref(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_vector_pair_fn_void_ptr::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<RandomNumberGenerator> {
    #[inline]
    pub unsafe fn emplace_isize_0(this: *mut Self, __args: *mut isize) -> *mut RandomNumberGenerator {
        __Cr___optional_destruct_base_48189::<RandomNumberGenerator>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_RandomNumberGenerator::__construct_isize(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_RandomNumberGenerator::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_FlagValue_i32_ref_0(
        this: *mut Self,
        __args: *mut FlagValue<i32>,
    ) -> *mut RandomNumberGenerator {
        __Cr___optional_destruct_base_48189::<RandomNumberGenerator>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_RandomNumberGenerator::__construct_FlagValue_i32_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_RandomNumberGenerator::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<BitVector, __optional_move_base_BitVector_0> {
    #[inline]
    pub unsafe fn __Cr_emplace_i32_Zone_ptr_ref_0_i32_ref_Zone_ptr_ref_467_a5a17(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut Zone,
    ) -> *mut BitVector {
        __Cr___optional_destruct_base_48189::<BitVector>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_BitVector::__Cr___construct_i32_Zone_ptr_ref_i32_ref_Zone_ptr_ref_163_f8a40(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_BitVector::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0> {
    #[inline]
    pub unsafe fn emplace_b0c8(
        this: *mut Self,
        __args: *mut *mut LiftoffAssembler,
        __args_2: *mut CpuFeature,
    ) -> *mut CpuFeatureScope {
        __Cr___optional_destruct_base_85709::<CpuFeatureScope>::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CpuFeatureScope::__construct_0a48(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_CpuFeatureScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<DisallowSandboxAccess> {
    #[inline]
    pub unsafe fn emplace_i8_array_ref_0(this: *mut Self, __args: *const [i8; 31]) -> *mut DisallowSandboxAccess {
        __Cr___optional_destruct_base_48189::<DisallowSandboxAccess>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DisallowSandboxAccess::__Cr___construct_i8_array_ref_i8_array_ref_163_544fe(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_DisallowSandboxAccess::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<FeedbackNexus, __optional_move_base_FeedbackNexus_1> {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_a989(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Handle<FeedbackVector>,
        __args_3: *mut FeedbackSlot,
    ) -> *mut FeedbackNexus {
        __Cr___optional_destruct_base_48189::<FeedbackNexus>::reset(
            this as *mut __Cr___optional_destruct_base_48189<FeedbackNexus>,
        );
        __optional_storage_base_FeedbackNexus::__construct_Isolate_ptr_ref_9d4f(
            this as *mut __optional_storage_base_FeedbackNexus,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_FeedbackNexus::__Cr___get_96e0b(this as *mut __optional_storage_base_FeedbackNexus)
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_a72c8(this: *mut Self) -> *mut FeedbackNexus {
        rt::check!(__optional_storage_base_FeedbackNexus::__Cr_has_value_const_8f61d(this as *const __optional_storage_base_FeedbackNexus), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_FeedbackNexus::__Cr___get_96e0b(this as *mut __optional_storage_base_FeedbackNexus)
    }
}

impl __Cr_optional_695cf<HandlerTable, __optional_move_base_HandlerTable_1> {
    #[inline]
    pub unsafe fn emplace_Tagged_BytecodeArray_0(
        this: *mut Self,
        __args: *mut internal_Tagged_c3d49<BytecodeArray>,
    ) -> *mut HandlerTable {
        __Cr___optional_destruct_base_48189::<HandlerTable>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_HandlerTable::__construct_Tagged_BytecodeArray(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_HandlerTable::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_4cc17<false>> {
    #[inline]
    pub unsafe fn __Cr_emplace_0_467_c3ee2(this: *mut Self) -> *mut internal_PerThreadAssertScopeEmpty_4cc17<false> {
        __Cr___optional_destruct_base_48189::<internal_PerThreadAssertScopeEmpty_4cc17<false>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DisallowHeapAccess::__Cr___construct_163_d4c67(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_DisallowHeapAccess::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_AllowHandleDereference {
    #[inline]
    pub unsafe fn __Cr_emplace_0_467_7c8f6(this: *mut Self) -> *mut internal_PerThreadAssertScopeEmpty_b2a27<true, 4> {
        __optional_destruct_base_AllowHandleDereference_1::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_AllowHandleDereference::__Cr___construct_163_b43e2(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_AllowHandleDereference::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0> {
    #[inline]
    pub unsafe fn emplace_Heap_ptr_ref_0(this: *mut Self, __args: *mut *mut Heap) -> *mut ProfilingMigrationObserver {
        __Cr___optional_destruct_base_85709::<ProfilingMigrationObserver>::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ProfilingMigrationObserver::__construct_Heap_ptr_ref_Heap_ptr_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_ProfilingMigrationObserver::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ZoneVector_u8 {
    #[inline]
    pub unsafe fn emplace_u8_ptr_ref_c4e3(
        this: *mut Self,
        __args: *const *const u8,
        __args_2: *mut *const u8,
        __args_3: *mut *mut Zone,
    ) -> *mut ZoneVector<u8> {
        __Cr___optional_destruct_base_85709::<ZoneVector<u8>>::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_u8::__construct_u8_ptr_ref_e7a6(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_ZoneVector_u8::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ZoneVector_ZoneVector_bool {
    #[inline]
    pub unsafe fn __Cr_emplace_Zone_ptr_ref_0_Zone_ptr_ref_467_96302(
        this: *mut Self,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<ZoneVector<bool>> {
        __optional_destruct_base_ZoneVector_ZoneVector_bool_0::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_ZoneVector_bool::__Cr___construct_Zone_ptr_ref_Zone_ptr_ref_163_e0320(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_ZoneVector_ZoneVector_bool::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<BytecodeLivenessMap> {
    #[inline]
    pub unsafe fn emplace_i32_Zone_ptr_0(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut Zone,
    ) -> *mut BytecodeLivenessMap {
        __Cr___optional_destruct_base_48189::<BytecodeLivenessMap>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_BytecodeLivenessMap::__construct_i32_Zone_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_BytecodeLivenessMap::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<NodeOriginTable, __optional_move_base_NodeOriginTable_0> {
    #[inline]
    pub unsafe fn emplace_TFGraph_ptr_0(this: *mut Self, __args: *mut *mut TFGraph) -> *mut NodeOriginTable {
        __Cr___optional_destruct_base_85709::<NodeOriginTable>::__Cr_reset_b960d(
            this as *mut __Cr___optional_destruct_base_85709<NodeOriginTable>,
        );
        __optional_storage_base_NodeOriginTable::__construct_TFGraph_ptr(
            this as *mut __optional_storage_base_NodeOriginTable,
            *__args,
        );
        __optional_storage_base_NodeOriginTable::__Cr___get_724cd(this as *mut __optional_storage_base_NodeOriginTable)
    }
}

impl __Cr_optional_695cf<UseMap, __optional_move_base_UseMap_0> {
    #[inline]
    pub unsafe fn emplace_Graph_ref_Zone_ptr_ref_0(
        this: *mut Self,
        __args: *mut Graph,
        __args_2: *mut *mut Zone,
    ) -> *mut UseMap {
        __Cr___optional_destruct_base_85709::<UseMap>::__Cr_reset_b960d(
            this as *mut __Cr___optional_destruct_base_85709<UseMap>,
        );
        __optional_storage_base_UseMap::__construct_Graph_ref_Zone_ptr_ref(
            this as *mut __optional_storage_base_UseMap,
            __args,
            *__args_2,
        );
        __optional_storage_base_UseMap::__Cr___get_724cd(this as *mut __optional_storage_base_UseMap)
    }
}

impl __Cr_optional_15d95<BuiltinComponent> {
    #[inline]
    pub unsafe fn emplace_a9ee(
        this: *mut Self,
        __args: *mut *const CallDescriptor,
        __args_2: *mut __Cr_optional_15d95<BytecodeHandlerData>,
    ) -> *mut BuiltinComponent {
        __Cr___optional_destruct_base_48189::<BuiltinComponent>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_BuiltinComponent::__construct_9e97(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_BuiltinComponent::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_c414 {
    #[inline]
    pub unsafe fn emplace_f74f(
        this: *mut Self,
        __args: *const ZoneSet<tuple_ValueNode_ptr_i32>,
    ) -> *mut IgnoreListCursor<tuple_ValueNode_ptr_i32> {
        __Cr___optional_destruct_base_48189::<IgnoreListCursor<tuple_ValueNode_ptr_i32>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_b722::__construct_e7cd(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_b722::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1> {
    #[inline]
    pub unsafe fn emplace_daf2(
        this: *mut Self,
        __args: *mut *const LoopEffects,
        __args_2: *mut ZoneSet<*mut ValueNode>,
        __args_3: *mut *mut KnownNodeAspects,
    ) -> *mut LoopInvariantPropertyFilter {
        __Cr___optional_destruct_base_48189::<LoopInvariantPropertyFilter>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_LoopInvariantPropertyFilter::__construct_b66a(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
            *__args_3,
        );
        __optional_storage_base_LoopInvariantPropertyFilter::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn emplace_41e4(
        this: *mut Self,
        __args: *mut *mut MaglevGraphBuilder,
        __args_2: *mut *mut ValueNode,
    ) -> *mut MapInference<MaglevGraphBuilder> {
        __Cr___optional_destruct_base_48189::<MapInference<MaglevGraphBuilder>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_MapInference_MaglevGraphBuilder::__construct_6294(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_MapInference_MaglevGraphBuilder::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional_Variable {
    #[inline]
    pub unsafe fn emplace_i32_0(
        this: *mut Self,
        __args: *mut i32,
    ) -> *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Variable_1::reset(&raw mut (*this).base.base.base.base.base.base);
        __Cr___optional_storage_base_Variable_cf16b::__Cr___construct_i32_i32_ref_163_8d31f(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __Cr___optional_storage_base_Variable_cf16b::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<FreezeCacheState> {
    #[inline]
    pub unsafe fn emplace_LiftoffAssembler_ref_0(
        this: *mut Self,
        __args: *mut LiftoffAssembler,
    ) -> *mut FreezeCacheState {
        __Cr___optional_destruct_base_48189::<FreezeCacheState>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_FreezeCacheState::__construct_LiftoffAssembler_ref(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_FreezeCacheState::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<temporal_rs_PartialDate> {
    #[inline]
    pub unsafe fn __Cr_value_a8d99(this: *mut Self) -> *mut temporal_rs_PartialDate {
        if !__optional_storage_base_PartialDate::__Cr_has_value_const_8f61d(
            this as *const __optional_storage_base_PartialDate,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_PartialDate::__Cr___get_96e0b(this as *mut __optional_storage_base_PartialDate)
    }
}
