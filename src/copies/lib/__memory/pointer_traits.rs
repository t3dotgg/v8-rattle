// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__hash_table::__hash_node_base___hash_node_string_void_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr,
};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_7a08, pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits___tree_node_string_void_ptr_ptr,
    pointer_traits_caf2, pointer_traits_ee1e, pointer_traits_f678, pointer_traits_pair_const_string_string_ptr,
    pointer_traits_pair_const_string_usize_ptr,
};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, __shared_ptr_emplace_00d4, __shared_ptr_emplace_05e3,
    __shared_ptr_emplace_0df9, __shared_ptr_emplace_19cc, __shared_ptr_emplace_2614, __shared_ptr_emplace_35ca,
    __shared_ptr_emplace_3784, __shared_ptr_emplace_3dd8, __shared_ptr_emplace_52b4, __shared_ptr_emplace_65ea,
    __shared_ptr_emplace_6989, __shared_ptr_emplace_8159, __shared_ptr_emplace_8f17, __shared_ptr_emplace_9d0a,
    __shared_ptr_emplace_AsyncCallbacks_4194, __shared_ptr_emplace_Counters_allocator_Counters,
    __shared_ptr_emplace_DefaultJobState_f6ca, __shared_ptr_emplace_Global_Value_b758,
    __shared_ptr_emplace_InjectedScript_02af, __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    __shared_ptr_emplace_Recorder_allocator_Recorder, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_SectionBuffer_f433, __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    __shared_ptr_emplace_WasmModule_allocator_WasmModule, __shared_ptr_emplace_WasmStreaming_68c6,
    __shared_ptr_emplace_bool_allocator_bool, __shared_ptr_emplace_c0e1, __shared_ptr_emplace_d581,
    __shared_ptr_emplace_dbc6, __shared_ptr_emplace_ecb4, __shared_ptr_emplace_string_allocator_string,
    __shared_ptr_emplace_vector_Chunk_26cb, __shared_ptr_emplace_vector_Chunk_ad4f,
    __shared_ptr_emplace_vector_Chunk_bdc7, __shared_ptr_emplace_vector_Chunk_fc5d,
    __shared_ptr_emplace_vector_u8_allocator_vector_u8, __shared_ptr_pointer_001c, __shared_ptr_pointer_099a,
    __shared_ptr_pointer_0a70, __shared_ptr_pointer_2e3b, __shared_ptr_pointer_32eb, __shared_ptr_pointer_3555,
    __shared_ptr_pointer_3e14, __shared_ptr_pointer_42e5, __shared_ptr_pointer_5c71, __shared_ptr_pointer_62d0,
    __shared_ptr_pointer_7016, __shared_ptr_pointer_71ef, __shared_ptr_pointer_7b24, __shared_ptr_pointer_8991,
    __shared_ptr_pointer_8da1, __shared_ptr_pointer_91e1, __shared_ptr_pointer_97fc, __shared_ptr_pointer_9833,
    __shared_ptr_pointer_BackingStore_ptr_3c1f, __shared_ptr_pointer_CancelToken_ptr_aa3d,
    __shared_ptr_pointer_Collator_ptr_0828, __shared_ptr_pointer_Coverage_ptr_c6c3,
    __shared_ptr_pointer_Duration_ptr_5809, __shared_ptr_pointer_FastApiData_ptr_b585,
    __shared_ptr_pointer_Instant_ptr_822d, __shared_ptr_pointer_JSHeapBroker_ptr_856b,
    __shared_ptr_pointer_Locale_ptr_4ded, __shared_ptr_pointer_NativeModule_ptr_a4b4,
    __shared_ptr_pointer_PlainDate_ptr_93a6, __shared_ptr_pointer_PlainTime_ptr_8013, __shared_ptr_pointer_a244,
    __shared_ptr_pointer_ac3c, __shared_ptr_pointer_c37f, __shared_ptr_pointer_d3b9, __shared_ptr_pointer_d801,
    __shared_ptr_pointer_ecfa, __shared_ptr_pointer_f6b5, __shared_ptr_pointer_i8_ptr_822f,
    __shared_ptr_pointer_vector_u8_ptr_2732,
};
use crate::lib::__tree::{
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_2ade, __tree_node_7f6d, __tree_node_base_void_ptr,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{
    pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_usize_usize,
};
use crate::lib::forward_list::{
    __forward_begin_node_2fe8, __forward_begin_node_9703, __forward_begin_node_a489, __forward_begin_node_d2f0,
    __forward_begin_node_ffaf, __forward_list_node_399f, __forward_list_node_564b,
    __forward_list_node_HeapNumberRequest_void_ptr, __forward_list_node_MessageDetails_void_ptr,
    __forward_list_node_const_AstRawString_ptr_void_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__hash_table::{
    __Cr___hash_node_base_a514_5a514, __Cr___hash_node_base_a514_fa514, __hash_node_base_00db, __hash_node_base_0370,
    __hash_node_base_03cf, __hash_node_base_0443, __hash_node_base_075a, __hash_node_base_0a34, __hash_node_base_0df2,
    __hash_node_base_11ab, __hash_node_base_1206, __hash_node_base_12ee, __hash_node_base_1402, __hash_node_base_1586,
    __hash_node_base_187c, __hash_node_base_1928, __hash_node_base_197b, __hash_node_base_1d6a, __hash_node_base_1f8b,
    __hash_node_base_1fcb, __hash_node_base_215a, __hash_node_base_216b, __hash_node_base_222c, __hash_node_base_23a4,
    __hash_node_base_240e, __hash_node_base_274b, __hash_node_base_279e, __hash_node_base_28e0, __hash_node_base_2aa0,
    __hash_node_base_2d7e, __hash_node_base_32de, __hash_node_base_336e, __hash_node_base_3395, __hash_node_base_343e,
    __hash_node_base_347d, __hash_node_base_39ca, __hash_node_base_3bbe, __hash_node_base_3cb5, __hash_node_base_3e37,
    __hash_node_base_3e5e, __hash_node_base_3f41, __hash_node_base_3f67, __hash_node_base_40d4, __hash_node_base_4107,
    __hash_node_base_4466, __hash_node_base_44e6, __hash_node_base_4589, __hash_node_base_46a5, __hash_node_base_4707,
    __hash_node_base_4850, __hash_node_base_48e7, __hash_node_base_4974, __hash_node_base_49ad, __hash_node_base_4a4c,
    __hash_node_base_4a58, __hash_node_base_4b55, __hash_node_base_4bd9, __hash_node_base_4c23, __hash_node_base_4fd1,
    __hash_node_base_4fdb, __hash_node_base_50f7, __hash_node_base_5474, __hash_node_base_566a, __hash_node_base_575d,
    __hash_node_base_576a, __hash_node_base_5c7a, __hash_node_base_5dc5, __hash_node_base_5e1b, __hash_node_base_621a,
    __hash_node_base_624e, __hash_node_base_6428, __hash_node_base_6dec, __hash_node_base_6e17, __hash_node_base_6f96,
    __hash_node_base_7111, __hash_node_base_72bd, __hash_node_base_736b, __hash_node_base_751e, __hash_node_base_7968,
    __hash_node_base_7b51, __hash_node_base_7ba7, __hash_node_base_7c32, __hash_node_base_7ca1, __hash_node_base_812e,
    __hash_node_base_8385, __hash_node_base_83ab, __hash_node_base_8480, __hash_node_base_8610, __hash_node_base_86ab,
    __hash_node_base_8948, __hash_node_base_8a54, __hash_node_base_8a6b, __hash_node_base_8ca3, __hash_node_base_8d79,
    __hash_node_base_90ec, __hash_node_base_91b8, __hash_node_base_920d, __hash_node_base_9321, __hash_node_base_949c,
    __hash_node_base_9697, __hash_node_base_972f, __hash_node_base_9739, __hash_node_base_9d25, __hash_node_base_9e93,
    __hash_node_base_9eba, __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    __hash_node_base___hash_node_OpIndex_void_ptr_ptr, __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
    __hash_node_base___hash_node_i32_void_ptr_ptr, __hash_node_base___hash_node_u32_void_ptr_ptr,
    __hash_node_base_a2c4, __hash_node_base_a3bc, __hash_node_base_a64b, __hash_node_base_a809, __hash_node_base_a8e8,
    __hash_node_base_a917, __hash_node_base_ab82, __hash_node_base_ad8e, __hash_node_base_afbc, __hash_node_base_b089,
    __hash_node_base_b21d, __hash_node_base_b5af, __hash_node_base_b790, __hash_node_base_b8d3, __hash_node_base_b91b,
    __hash_node_base_b968, __hash_node_base_b990, __hash_node_base_bb67, __hash_node_base_bc70, __hash_node_base_bd74,
    __hash_node_base_be2e, __hash_node_base_bf86, __hash_node_base_c07d, __hash_node_base_c0bd, __hash_node_base_c2fb,
    __hash_node_base_c47a, __hash_node_base_c782, __hash_node_base_c8a3, __hash_node_base_c8c2, __hash_node_base_c997,
    __hash_node_base_c9f8, __hash_node_base_cd1f, __hash_node_base_ce3c, __hash_node_base_ce89, __hash_node_base_d106,
    __hash_node_base_d268, __hash_node_base_d2f5, __hash_node_base_d668, __hash_node_base_d69b, __hash_node_base_d7aa,
    __hash_node_base_d7d3, __hash_node_base_d89f, __hash_node_base_ddde, __hash_node_base_de23, __hash_node_base_e0f6,
    __hash_node_base_e199, __hash_node_base_e1ce, __hash_node_base_e37f, __hash_node_base_e528, __hash_node_base_e612,
    __hash_node_base_e8f9, __hash_node_base_e959, __hash_node_base_eb0c, __hash_node_base_ecac, __hash_node_base_ed8e,
    __hash_node_base_edbe, __hash_node_base_ef42, __hash_node_base_f02a, __hash_node_base_f4a0, __hash_node_base_f731,
    __hash_node_base_fade, __hash_node_base_fafc, __hash_node_base_fb85, __hash_node_base_fc49, __hash_node_base_fdff,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_BreakLocation_ptr_0e1bb, __Cr___wrap_iter_CallbackData_ptr_855c7,
    __Cr___wrap_iter_CallbackData_ptr_f6f0e, __Cr___wrap_iter_Entry_ptr_8e023,
    __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d, __Cr___wrap_iter_const_Kind_ptr_15281,
    __Cr___wrap_iter_const_Kind_ptr_d300a, __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321, __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86, __wrap_iter_0d59, __wrap_iter_14cf, __wrap_iter_2cb0,
    __wrap_iter_2ed5, __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_9cd7,
    __wrap_iter_AddressRegion_ptr, __wrap_iter_AllocationObserverCounter_ptr, __wrap_iter_AllocationObserver_ptr_ptr,
    __wrap_iter_BasePage_ptr_ptr, __wrap_iter_BuiltinDensitySlot_ptr, __wrap_iter_CaseInfo_ptr,
    __wrap_iter_Cluster_ptr_ptr, __wrap_iter_CompilationDependency_ptr_ptr, __wrap_iter_CoverageBlock_ptr,
    __wrap_iter_HeapBase_ptr_ptr, __wrap_iter_HeapSnapshotTask_ptr_ptr, __wrap_iter_Isolate_ptr_ptr,
    __wrap_iter_Job_ptr_ptr, __wrap_iter_LargePage_ptr_ptr, __wrap_iter_LogEventListener_ptr_ptr,
    __wrap_iter_MemoryRange_ptr, __wrap_iter_MoveListener_ptr_ptr, __wrap_iter_MutablePage_ptr_ptr,
    __wrap_iter_NumberFormatSpan_ptr, __wrap_iter_ObjectData_ptr, __wrap_iter_PooledPage_ptr,
    __wrap_iter_PooledVirtualMemory_ptr, __wrap_iter_Sampler_ptr_ptr, __wrap_iter_SharedFunctionInfoAndCount_ptr,
    __wrap_iter_String16_ptr, __wrap_iter_SweepingState_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_Variable_ptr_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_WasmCompilationUnit_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_WeakScriptHandle_ptr, __wrap_iter_Zone_ptr_ptr, __wrap_iter_a013,
    __wrap_iter_const_BasePage_ptr_ptr, __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr,
    __wrap_iter_const_ExternalPointerTag_ptr, __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __wrap_iter_const_ValueNode_ptr_ptr, __wrap_iter_const_WasmMemory_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_dceb, __wrap_iter_e13a, __wrap_iter_eba5, __wrap_iter_ed40,
    __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_fn_ptr, __wrap_iter_i32_ptr,
    __wrap_iter_pair_usize_NormalPage_ptr_ptr, __wrap_iter_pair_usize_u32_ptr, __wrap_iter_pair_usize_usize_ptr,
    __wrap_iter_u32_ptr, __wrap_iter_u8_ptr, __wrap_iter_unique_ptr_CpuProfile_ptr,
    __wrap_iter_unique_ptr_HeapSnapshot_ptr, __wrap_iter_unique_ptr_WasmCode_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_HeapSnapshot, unique_ptr_WasmCode,
    unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::{
    __Cr___tree_node_Segment_void_ptr_06d8a, __Cr___tree_node_Segment_void_ptr_0e26b,
    __Cr___tree_node_Segment_void_ptr_9b7e3, __Cr___tree_node_Segment_void_ptr_b157e, __tree_node_00c2,
    __tree_node_0184, __tree_node_020e, __tree_node_05fb, __tree_node_084e, __tree_node_0dde, __tree_node_0f1e,
    __tree_node_117c, __tree_node_11e7, __tree_node_1ad7, __tree_node_1af7, __tree_node_1f21, __tree_node_24fd,
    __tree_node_2807, __tree_node_2b94, __tree_node_2cbb, __tree_node_3004, __tree_node_3008, __tree_node_3144,
    __tree_node_3428, __tree_node_36ca, __tree_node_384f, __tree_node_3baf, __tree_node_3bdf, __tree_node_3e1f,
    __tree_node_43a7, __tree_node_44d3, __tree_node_47d6, __tree_node_47e4, __tree_node_48d6, __tree_node_4a0d,
    __tree_node_4ae9, __tree_node_5033, __tree_node_5333, __tree_node_53ab, __tree_node_5666, __tree_node_5714,
    __tree_node_59ea, __tree_node_5e68, __tree_node_6134, __tree_node_6270, __tree_node_651f, __tree_node_66eb,
    __tree_node_685b, __tree_node_6a12, __tree_node_6ae1, __tree_node_6d9e, __tree_node_732c, __tree_node_73e4,
    __tree_node_73f1, __tree_node_77c2, __tree_node_7b5e, __tree_node_817c, __tree_node_81d7, __tree_node_8291,
    __tree_node_8293, __tree_node_84b9, __tree_node_8aee, __tree_node_8b9f, __tree_node_8be6, __tree_node_8e2d,
    __tree_node_8e5b, __tree_node_8f77, __tree_node_9127, __tree_node_93b1, __tree_node_954c, __tree_node_967c,
    __tree_node_97ae, __tree_node_97bc, __tree_node_9c0f, __tree_node_9cf2, __tree_node_9f1a,
    __tree_node_AddressRegion_void_ptr, __tree_node_BasicBlock_ptr_void_ptr, __tree_node_Builtin_void_ptr,
    __tree_node_Candidate_void_ptr, __tree_node_ElementsKind_void_ptr, __tree_node_Handle_SourceTextModule_void_ptr,
    __tree_node_HeapObjectHeader_ptr_void_ptr, __tree_node_Impl_ptr_void_ptr,
    __tree_node_InlinedAllocation_ptr_void_ptr, __tree_node_InstructionOperand_void_ptr,
    __tree_node_LiveRange_ptr_void_ptr, __tree_node_Node_ptr_void_ptr, __tree_node_OpIndex_void_ptr,
    __tree_node_PropertyKey_void_ptr, __tree_node_RpoNumber_void_ptr, __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    __tree_node_String16_void_ptr, __tree_node_Tagged_AccessorPair_void_ptr, __tree_node_ValueNode_ptr_void_ptr,
    __tree_node_Variable_ptr_void_ptr, __tree_node_WeakCallbackItem_void_ptr,
    __tree_node___value_type_f64_u32_void_ptr, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u32_bool_void_ptr, __tree_node___value_type_u32_i32_void_ptr,
    __tree_node___value_type_u32_string_void_ptr, __tree_node___value_type_u32_u32_void_ptr,
    __tree_node___value_type_u8_u8_void_ptr, __tree_node___value_type_usize_i32_void_ptr,
    __tree_node___value_type_usize_u32_void_ptr, __tree_node_a021, __tree_node_a0cb, __tree_node_a2d9,
    __tree_node_a337, __tree_node_a56f, __tree_node_a66a, __tree_node_adf4, __tree_node_ae1d, __tree_node_b09d,
    __tree_node_b17c, __tree_node_b1f7, __tree_node_b2bc, __tree_node_b63b, __tree_node_b6a4, __tree_node_b6f5,
    __tree_node_b798, __tree_node_ba8e, __tree_node_bafa, __tree_node_bb96, __tree_node_bc6c, __tree_node_bd7b,
    __tree_node_c255, __tree_node_c9a1, __tree_node_cc8f, __tree_node_const_Block_ptr_void_ptr,
    __tree_node_const_MemoryChunk_ptr_void_ptr, __tree_node_d1cc, __tree_node_d1ff, __tree_node_d314, __tree_node_d317,
    __tree_node_d3eb, __tree_node_d506, __tree_node_daaa, __tree_node_dafc, __tree_node_e1ab, __tree_node_e44b,
    __tree_node_e851, __tree_node_eb0c, __tree_node_ebeb, __tree_node_efc7, __tree_node_f220, __tree_node_f711,
    __tree_node_f713, __tree_node_f73a, __tree_node_fa79, __tree_node_i32_void_ptr,
    __tree_node_shared_ptr_NativeModule_void_ptr, __tree_node_string_view_void_ptr,
    __tree_node_tuple_ValueNode_ptr_i32_void_ptr, __tree_node_u16_void_ptr, __tree_node_u32_void_ptr,
    __tree_node_usize_void_ptr, __tree_node_void_ptr_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, __Cr_pair_const_Node_ptr_FieldInfo_d297f,
    __Cr_pair_const_OpIndex_BaseData_6c8c3, __Cr_pair_const_void_ptr_usize_3db30, __Cr_pair_const_void_ptr_usize_ee42e,
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_01e1, pair_0776, pair_0809, pair_08b5, pair_0cf4,
    pair_1640, pair_1c35, pair_1e97, pair_24f3, pair_252d, pair_265f, pair_2ce0, pair_303e, pair_3580, pair_3980,
    pair_399f, pair_3afd, pair_3fd4, pair_454e, pair_4b1c, pair_4d17, pair_5713, pair_58c7, pair_6a94, pair_6c8f,
    pair_6cf0, pair_6e40, pair_70af, pair_71a7, pair_71cf, pair_7640, pair_7c56, pair_7cc8, pair_82de, pair_8a5b,
    pair_8f31, pair_90cb, pair_9265, pair_9d2f, pair_String16_5977, pair_a2f2, pair_a4c2, pair_b3e6, pair_c629,
    pair_c714, pair_c823, pair_c9b4, pair_cce8, pair_cfb2, pair_const_AstRawString_ptr_Entry_ptr,
    pair_const_BasicBlock_ptr_Block_ptr, pair_const_BasicBlock_ptr_Node_ptr, pair_const_Block_ptr_IterationCount,
    pair_const_Block_ptr_LoopInfo, pair_const_Builtin_CallProbabilities, pair_const_Builtin_CallProbability,
    pair_const_Builtin_Cluster_ptr, pair_const_Builtin_c3f5, pair_const_Builtin_u32, pair_const_Bytecode_0f59,
    pair_const_DeoptFrame_ptr_i32, pair_const_Handle_HeapObject_usize, pair_const_Impl_ptr_Node_ptr,
    pair_const_Impl_ptr_vector_Node_ptr, pair_const_InstructionOperand_i32, pair_const_Isolate_ptr_HeadAndTail,
    pair_const_JSDispatchHandle_u32, pair_const_Key_5a77, pair_const_Label_ptr_vector_i32, pair_const_LoadOp_ptr_b329,
    pair_const_MapRef_ZoneVector_MapRef, pair_const_MoveKey_usize, pair_const_MutablePage_ptr_isize,
    pair_const_NodeBase_ptr_OpIndex, pair_const_Node_ptr_89b7, pair_const_Node_ptr_ba2b, pair_const_Node_ptr_bool,
    pair_const_Node_ptr_c34f, pair_const_Node_ptr_e8ba, pair_const_Node_ptr_i32, pair_const_OpIndex_99ac,
    pair_const_OpIndex_OpIndex, pair_const_OpIndex_PackNode_ptr, pair_const_OpIndex_ValueType, pair_const_OpIndex_dd4e,
    pair_const_OpIndex_de11, pair_const_OpIndex_usize, pair_const_RootIndex_RootConstant_ptr,
    pair_const_RpoNumber_2a84, pair_const_RpoNumber_2ac4, pair_const_RpoNumber_a982, pair_const_Scope_ptr_i32,
    pair_const_String16_011b, pair_const_String16_041c, pair_const_String16_094e, pair_const_String16_50e4,
    pair_const_String16_7018, pair_const_String16_BreakpointInfo, pair_const_String16_unique_ptr_Value,
    pair_const_String16_unordered_set_i32, pair_const_String16_vector_i32, pair_const_Tagged_Map_7408,
    pair_const_Tagged_Smi_u32, pair_const_ThreadId_3104, pair_const_TopLevelLiveRange_ptr_Vote,
    pair_const_TopLevelLiveRange_ptr_i32, pair_const_V8RuntimeAgentImpl_ptr_i32, pair_const_ValueNode_ptr_NodeUse,
    pair_const_ValueNode_ptr_Range, pair_const_Variable_Node_ptr, pair_const_Vector_const_u32_Tree_ptr,
    pair_const_VirtualObject_ptr_i32, pair_const_Zone_ptr_usize, pair_const_f64_u32, pair_const_f64_unique_ptr_Task,
    pair_const_i32_3936, pair_const_i32_3b35, pair_const_i32_534b, pair_const_i32_5ad5, pair_const_i32_5d17,
    pair_const_i32_6dc7, pair_const_i32_71f1, pair_const_i32_7628, pair_const_i32_8970, pair_const_i32_BasicBlock_ptr,
    pair_const_i32_CaseClause_ptr, pair_const_i32_Constant, pair_const_i32_ContextScopeInfo,
    pair_const_i32_Environment_ptr, pair_const_i32_Global_Value, pair_const_i32_Handle_Object,
    pair_const_i32_Handle_ScopeInfo, pair_const_i32_Handle_Script, pair_const_i32_InductionVariable_ptr,
    pair_const_i32_Int32Constant_ptr, pair_const_i32_JumpInfo, pair_const_i32_Node_ptr, pair_const_i32_OsrScopeState,
    pair_const_i32_PerContextData, pair_const_i32_PhiMapValue_ptr, pair_const_i32_ProfileStackTrace,
    pair_const_i32_ScheduleGraphNode_ptr, pair_const_i32_ScriptData, pair_const_i32_Segment,
    pair_const_i32_SmallVector_i32_32, pair_const_i32_SmiConstant_ptr, pair_const_i32_String16,
    pair_const_i32_Tagged_ScopeInfo, pair_const_i32_V8DebuggerId, pair_const_i32_Variable, pair_const_i32_cd36,
    pair_const_i32_cecd, pair_const_i32_de31, pair_const_i32_ee60, pair_const_i32_f71e, pair_const_i32_i32,
    pair_const_i32_set_Builtin, pair_const_i32_unordered_set_i32, pair_const_i32_usize,
    pair_const_i32_vector_Sampler_ptr, pair_const_i32_vector_i32, pair_const_isize_649c,
    pair_const_isize_IntPtrConstant_ptr, pair_const_isize_Node_ptr, pair_const_pair_i32_String16_f64,
    pair_const_pair_i32_String16_i32, pair_const_pair_i32_i32_i32, pair_const_pair_i32_i8_Node_ptr,
    pair_const_pair_isize_i8_Node_ptr, pair_const_pair_isize_isize_i32, pair_const_pair_usize_usize_bool,
    pair_const_pair_usize_usize_u32, pair_const_string_Builtin, pair_const_string_InstanceType,
    pair_const_string_MeasureUnit, pair_const_string_OrderedStats, pair_const_string_PhaseStats,
    pair_const_string_const_string, pair_const_string_d470, pair_const_string_efc8, pair_const_string_i32,
    pair_const_string_pair_usize_usize, pair_const_string_unique_ptr_Calendar, pair_const_string_vector_Flag_ptr,
    pair_const_u32_47c0, pair_const_u32_4915, pair_const_u32_6641, pair_const_u32_BranchHint,
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u32_FunctionTypeFeedback,
    pair_const_u32_MovableLabel, pair_const_u32_NameMap, pair_const_u32_NodeObservation_ptr, pair_const_u32_State,
    pair_const_u32_Uint32Constant_ptr, pair_const_u32_VirtualObject_ptr, pair_const_u32_WireBytesRef,
    pair_const_u32_acfb, pair_const_u32_bool, pair_const_u32_e47d, pair_const_u32_string, pair_const_u32_u32,
    pair_const_u32_usize_ptr, pair_const_u32_vector_UniqueArray_i8, pair_const_u32_vector_pair_u32_u8,
    pair_const_u32_vector_u32, pair_const_u8_ptr_5332, pair_const_u8_u8, pair_const_usize_013f, pair_const_usize_0dee,
    pair_const_usize_418c, pair_const_usize_70c8, pair_const_usize_Cancelable_ptr, pair_const_usize_CodeEntryMapInfo,
    pair_const_usize_Float64Constant_ptr, pair_const_usize_Global_Context, pair_const_usize_HeapConstant_ptr,
    pair_const_usize_JitAllocation, pair_const_usize_JitPage_ptr, pair_const_usize_RangeStack,
    pair_const_usize_WasmCodePointer, pair_const_usize_WasmCode_ptr, pair_const_usize_const_u16_ptr,
    pair_const_usize_const_u8_ptr, pair_const_usize_i32, pair_const_usize_u32, pair_const_usize_unique_ptr_WasmCode,
    pair_const_usize_unique_ptr_i8_array, pair_const_usize_vector_usize, pair_const_usize_void_ptr,
    pair_const_void_ptr_43a2, pair_const_void_ptr_6be0, pair_const_void_ptr_HeadAndTail,
    pair_const_void_ptr_const_void_ptr, pair_const_void_ptr_ptr_u8_ptr, pair_const_void_ptr_void_ptr_ptr, pair_d8d8,
    pair_df50, pair_e8fa, pair_f37d, pair_f3ab, pair_f7aa, pair_fa6c, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8, pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::list::{
    __list_node_2e71, __list_node_BFEntry_void_ptr, __list_node_Bracket_void_ptr, __list_node_BytecodeLabel_void_ptr,
    __list_node_EntryBuilder_void_ptr, __list_node_Lookaround_ptr_void_ptr, __list_node_Request_void_ptr,
    __list_node_base_4327, __list_node_base_75da, __list_node_base_BFEntry_void_ptr, __list_node_base_Bracket_void_ptr,
    __list_node_base_BytecodeLabel_void_ptr, __list_node_base_EntryBuilder_void_ptr,
    __list_node_base_Lookaround_ptr_void_ptr, __list_node_base_Request_void_ptr, __list_node_base_u32_void_ptr,
    __list_node_d1f4, __list_node_u32_void_ptr,
};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{WasmExport, WasmMemory};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_u16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_u16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e326 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_97d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_73ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2710 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e074 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_98b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4002 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_af6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_2739_c2739 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_988c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_90ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u8_u8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7401 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_208d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e541 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u32_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0216 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_db77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cd44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ba1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_usize_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_usize_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e5ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8390 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0390 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_73a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c04d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_447c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_93c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2331 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dfea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ce1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6860 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c405 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a73a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6097 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b8a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_05c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_20eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_67e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d71d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_548c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_u8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_AddressRegion_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_CanonicalGroup_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b7b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c478 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8956 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_406f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3c31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c6d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a2b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b2e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a985 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4650 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ef8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_749a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_72ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0637 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3acb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e108 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2363 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6461 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2b10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ee15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_63ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5033 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f550 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9df8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_848d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2dbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4a03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_33bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0cbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6960 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9242 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_89c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0ac6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7075 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c63f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4288 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1beb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5932 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a271 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9070 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5b6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1fe6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4b5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_32df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e85d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8719 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bf13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4595 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9653 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4076 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_688f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_16f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_677f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d014 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6aaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f409 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_04cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a6e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f371 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0d31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a549 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_678e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_17e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d2a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a628 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ff8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_82b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0d3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_300f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4bf4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_07d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_060e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_029f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_48e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a737 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e7df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5b24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bc73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f9b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3bbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0683 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_727c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a016 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_855d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c019 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b6c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_76fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d8e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_50e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d70b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_38af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_27b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0cb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_db0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f933 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_23a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cb75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c0f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0c23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_650c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c8df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_af82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9f73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b68b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fcbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9a8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b22a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_705d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ea45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6c06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9c64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_64f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ad6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c17b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6636 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1b84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_134c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4631 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a34e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1b4c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9201 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2866 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9e12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2966 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e8b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9775 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4bfc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3706 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_acd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_375a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a40f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a02d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5f3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7882 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ff6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dac1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_02ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_effe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_u32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_Request_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_Bracket_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b387 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_BFEntry_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_63fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1cae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3ffd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5ed9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_60bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_219a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c7bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_35c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f42f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_384a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2fee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7eba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cf59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_453d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_df14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7085 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_85f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f077 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e37e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efa7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6a5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6052 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3f71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f358 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f78f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_edf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2708 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_39b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cfb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_6895_16895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_30de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_043f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5375 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7770 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7b8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_52a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4181 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_55b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_be8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_764a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e409 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_609c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ecfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8ce5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2bcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5db4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c489 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bfd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3365 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_14c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6ca1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6b14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_71f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2161 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ca42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2398 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_2739_52739 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d783 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1103 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d494 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6fcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2d60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_50bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0277 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_767a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f7f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_092c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u16_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_62cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0941 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8395 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9a39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_i32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6a5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_106e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d919 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_722d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_49f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8e42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cdf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_89f2_f89f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_74fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_18b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5105 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9576 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4ed9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_560a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4515 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b796 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b2e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7148 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8dfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c5d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cc67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_229d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_23ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7f42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e107 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9b7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fe5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b7c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2d7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b347 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_635c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ea60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_46eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8a15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_940b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_914b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9993 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_abca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_633e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_add3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_060b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5202 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2223 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7d8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9859 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a812 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_52bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a8d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2fc8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_51a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8ebd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3bd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d403 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2c22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a8a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_efda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ab1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bcd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_66ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bd24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3071 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3220 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_26b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2e49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_70fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bb97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3eab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0af0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2bae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_937e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5da7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e1e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ad90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_869c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_6895_46895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_da47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d512 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c313 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_522b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e2ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bbb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_154b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_726a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_81d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c6ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1f3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b591 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c761 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c132 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b6f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f8f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0b75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_27bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_93e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8dd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f82d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7918 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_usize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_Builtin_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aec3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_38ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a789 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3932 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_57f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8b9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_OpIndex_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_034b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3042 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_58da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f2d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d245 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_f64_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_OsrScopeState_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Segment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b455 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_set_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f43b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5c1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c4eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9704 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d24f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_vector_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_47f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b830 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Global_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_08e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_ScriptData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Handle_Object_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9621 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Handle_Script_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_JumpInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3d4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5d69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6bb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0c45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c978 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_89f2_989f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_276b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e4ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_801a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b801 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_06f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1e1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_String16_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d39c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c583 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_V8DebuggerId_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_219c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_isize_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3424 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f182 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_pair_i32_i32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5a01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_74da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f4aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_36c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2c7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_420f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cdf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2679 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6044 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_PhaseStats_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d263 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a694 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5918 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c60e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_vector_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0667 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_usize_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2416 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4951 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8555 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_MovableLabel_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_NameMap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7886 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_WireBytesRef_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_651d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_036e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_584f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9bdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_08fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_34ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_baae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_RangeStack_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_42a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_547c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_JitPage_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7765 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c651 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aa3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3f21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3986 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7dc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d94a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_53da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fa3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Builtin_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_39fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9e1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dcc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bae2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f002 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_923f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_792a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a3e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f71e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_21ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Tagged_Smi_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_MoveKey_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b36a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_33bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d5ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_081e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_43ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9946 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2527 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2110 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f713 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fca2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7c1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_OpIndex_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3a96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_BaseData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_OpIndex_ValueType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_02be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8898 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_513a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1bb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f85e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3951 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_00ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9604 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b632 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5413 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e26d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a6f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_62cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cbdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b754 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3cc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_422f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f8ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b77b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2ef7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dd51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bfa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0160 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d782 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a4c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0531 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_66c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b336 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3eda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9042 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_34e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7fdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_527a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a2d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Scope_ptr_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Zone_ptr_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cd20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_603b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a52d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Node_ptr_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Node_ptr_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_082d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_da9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a62d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_77be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_831a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2422 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_213d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b268 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a913 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fc00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a319 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4185 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_616d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_795a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ee9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3abd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d6f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_be7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0029 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_Bracket_ptr {
    pub _empty: u8,
}

impl pointer_traits_u16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut u16) -> *mut u16 { __r }
}

impl pointer_traits_const_u16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const u16) -> *const u16 { __r }
}

impl pointer_traits_const_pair_const_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_i32) -> *const pair_const_i32_i32 { __r }
}

impl pointer_traits_0256 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_set_Builtin) -> *const pair_const_i32_set_Builtin { __r }
}

impl pointer_traits_e326 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_f71e) -> *const pair_const_i32_f71e { __r }
}

impl pointer_traits_6d72 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_8970) -> *const pair_const_i32_8970 { __r }
}

impl pointer_traits_7b58 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_3b35) -> *const pair_const_i32_3b35 { __r }
}

impl pointer_traits_1227 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Global_Value) -> *const pair_const_i32_Global_Value { __r }
}

impl pointer_traits_97d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_CaseClause_ptr) -> *const pair_const_i32_CaseClause_ptr { __r }
}

impl pointer_traits_f1fb {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Handle_Script) -> *const pair_const_i32_Handle_Script { __r }
}

impl pointer_traits_65db {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_Constant) -> *const pair_const_i32_Constant { __r }
}

impl pointer_traits_73ac {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_i32_InductionVariable_ptr,
    ) -> *const pair_const_i32_InductionVariable_ptr {
        __r
    }
}

impl pointer_traits_2710 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_cecd) -> *const pair_const_i32_cecd { __r }
}

impl pointer_traits_e074 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_String16) -> *const pair_const_i32_String16 { __r }
}

impl pointer_traits_98b6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_isize_649c) -> *const pair_const_isize_649c { __r }
}

impl pointer_traits_4002 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_i32_i32_i32) -> *const pair_const_pair_i32_i32_i32 { __r }
}

impl pointer_traits_9ae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_isize_isize_i32) -> *const pair_const_pair_isize_isize_i32 {
        __r
    }
}

impl pointer_traits_b642 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_pair_usize_usize_bool) -> *const pair_const_pair_usize_usize_bool {
        __r
    }
}

impl pointer_traits_00f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_265f) -> *const pair_265f { __r }
}

impl pointer_traits_af6a {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_a2f2) -> *const pair_a2f2 { __r }
}

impl __Cr_pointer_traits_2739_c2739 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_const_string) -> *const pair_const_string_const_string {
        __r
    }
}

impl pointer_traits_d5cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_OrderedStats) -> *const pair_const_string_OrderedStats {
        __r
    }
}

impl pointer_traits_988c {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_PhaseStats) -> *const pair_const_string_PhaseStats { __r }
}

impl pointer_traits_90ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_9d2f) -> *const pair_9d2f { __r }
}

impl pointer_traits_7b72 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u8_ptr_5332) -> *const pair_const_u8_ptr_5332 { __r }
}

impl pointer_traits_const_pair_const_u8_u8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u8_u8) -> *const pair_const_u8_u8 { __r }
}

impl pointer_traits_7401 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_vector_pair_u32_u8,
    ) -> *const pair_const_u32_vector_pair_u32_u8 {
        __r
    }
}

impl pointer_traits_208d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_6641) -> *const pair_const_u32_6641 { __r }
}

impl pointer_traits_const_pair_const_u32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_u32) -> *const pair_const_u32_u32 { __r }
}

impl pointer_traits_56c9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_usize_ptr) -> *const pair_const_u32_usize_ptr { __r }
}

impl pointer_traits_e541 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_BranchHint) -> *const pair_const_u32_BranchHint { __r }
}

impl pointer_traits_65d7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_4915) -> *const pair_const_u32_4915 { __r }
}

impl pointer_traits_const_pair_const_u32_State_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_State) -> *const pair_const_u32_State { __r }
}

impl pointer_traits_0216 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_VirtualObject_ptr) -> *const pair_const_u32_VirtualObject_ptr {
        __r
    }
}

impl pointer_traits_fb16 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_BranchHintMap) -> *const pair_const_u32_BranchHintMap { __r }
}

impl pointer_traits_db77 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_CompilationPriority,
    ) -> *const pair_const_u32_CompilationPriority {
        __r
    }
}

impl pointer_traits_cd44 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_u32_FunctionTypeFeedback,
    ) -> *const pair_const_u32_FunctionTypeFeedback {
        __r
    }
}

impl pointer_traits_4ba1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_0dee) -> *const pair_const_usize_0dee { __r }
}

impl pointer_traits_const_pair_const_usize_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_u32) -> *const pair_const_usize_u32 { __r }
}

impl pointer_traits_const_pair_const_usize_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_usize) -> *const pair_const_usize_usize { __r }
}

impl pointer_traits_e5ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_RangeStack) -> *const pair_const_usize_RangeStack { __r }
}

impl pointer_traits_8390 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_JitAllocation) -> *const pair_const_usize_JitAllocation {
        __r
    }
}

impl pointer_traits_0390 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_JitPage_ptr) -> *const pair_const_usize_JitPage_ptr { __r }
}

impl pointer_traits_73a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_usize_WasmCode_ptr) -> *const pair_const_usize_WasmCode_ptr { __r }
}

impl pointer_traits_c04d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_08b5) -> *const pair_08b5 { __r }
}

impl pointer_traits_447c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_AstRawString_ptr_Entry_ptr,
    ) -> *const pair_const_AstRawString_ptr_Entry_ptr {
        __r
    }
}

impl pointer_traits_93c0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_Builtin_CallProbability,
    ) -> *const pair_const_Builtin_CallProbability {
        __r
    }
}

impl pointer_traits_2331 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_c714) -> *const pair_c714 { __r }
}

impl pointer_traits_dfea {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_cfb2) -> *const pair_cfb2 { __r }
}

impl pointer_traits_4ce1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_1e97) -> *const pair_1e97 { __r }
}

impl pointer_traits_6860 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Variable_Node_ptr) -> *const pair_const_Variable_Node_ptr { __r }
}

impl pointer_traits_c405 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_Block_ptr_IterationCount,
    ) -> *const pair_const_Block_ptr_IterationCount {
        __r
    }
}

impl pointer_traits_a73a {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Block_ptr_LoopInfo) -> *const pair_const_Block_ptr_LoopInfo { __r }
}

impl pointer_traits_81e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_OpIndex_ValueType) -> *const pair_const_OpIndex_ValueType { __r }
}

impl pointer_traits_0a64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Bytecode_0f59) -> *const pair_const_Bytecode_0f59 { __r }
}

impl pointer_traits_6097 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_c9b4) -> *const pair_c9b4 { __r }
}

impl pointer_traits_19d4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_String16_unique_ptr_Value,
    ) -> *const pair_const_String16_unique_ptr_Value {
        __r
    }
}

impl pointer_traits_b8a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_89b7) -> *const pair_const_Node_ptr_89b7 { __r }
}

impl pointer_traits_05c5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_Node_ptr_FieldInfo_d297f,
    ) -> *const __Cr_pair_const_Node_ptr_FieldInfo_d297f {
        __r
    }
}

impl pointer_traits_20eb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __r
    }
}

impl pointer_traits_67e2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_c34f) -> *const pair_const_Node_ptr_c34f { __r }
}

impl pointer_traits_d71d {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Node_ptr_ba2b) -> *const pair_const_Node_ptr_ba2b { __r }
}

impl pointer_traits_548c {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_5713) -> *const pair_5713 { __r }
}

impl pointer_traits_19c3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_void_ptr_6be0) -> *const pair_const_void_ptr_6be0 { __r }
}

impl pointer_traits_const_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const string) -> *const string { __r }
}

impl pointer_traits_const_u8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const u8) -> *const u8 { __r }
}

impl pointer_traits_const_AddressRegion_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const AddressRegion) -> *const AddressRegion { __r }
}

impl pointer_traits_const_CanonicalGroup_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const TypeCanonicalizer_CanonicalGroup) -> *const TypeCanonicalizer_CanonicalGroup {
        __r
    }
}

impl pointer_traits_0f51 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> *const TypeCanonicalizer_CanonicalSingletonGroup {
        __r
    }
}

impl pointer_traits_b7b7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_2fe8) -> *mut __forward_begin_node_2fe8 { __r }
}

impl pointer_traits_c478 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_9703) -> *mut __forward_begin_node_9703 { __r }
}

impl pointer_traits_8956 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_a489) -> *mut __forward_begin_node_a489 { __r }
}

impl pointer_traits_406f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_d2f0) -> *mut __forward_begin_node_d2f0 { __r }
}

impl pointer_traits_3c31 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_begin_node_ffaf) -> *mut __forward_begin_node_ffaf { __r }
}

impl pointer_traits_c6d8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
    ) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_a2b9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_list_node_399f) -> *mut __forward_list_node_399f { __r }
}

impl pointer_traits_b2e9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __forward_list_node_564b) -> *mut __forward_list_node_564b { __r }
}

impl pointer_traits_6ee9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_HeapNumberRequest_void_ptr,
    ) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
        __r
    }
}

impl pointer_traits_a985 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __forward_list_node_MessageDetails_void_ptr,
    ) -> *mut __forward_list_node_MessageDetails_void_ptr {
        __r
    }
}

impl pointer_traits_4650 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3f41) -> *mut __hash_node_base_3f41 { __r }
}

impl pointer_traits_ef8a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e0f6) -> *mut __hash_node_base_e0f6 { __r }
}

impl pointer_traits_9794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c997) -> *mut __hash_node_base_c997 { __r }
}

impl pointer_traits_749a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1d6a) -> *mut __hash_node_base_1d6a { __r }
}

impl pointer_traits_d842 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_949c) -> *mut __hash_node_base_949c { __r }
}

impl pointer_traits_72ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_86ab) -> *mut __hash_node_base_86ab { __r }
}

impl pointer_traits_0637 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ab82) -> *mut __hash_node_base_ab82 { __r }
}

impl pointer_traits_3acb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_i32_ptr_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_e108 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_i32_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_i32_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_1487 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3e5e) -> *mut __hash_node_base_3e5e { __r }
}

impl pointer_traits_b1d8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3e37) -> *mut __hash_node_base_3e37 { __r }
}

impl pointer_traits_2363 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_2aa0) -> *mut __hash_node_base_2aa0 { __r }
}

impl pointer_traits_7e06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1402) -> *mut __hash_node_base_1402 { __r }
}

impl pointer_traits_5779 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_72bd) -> *mut __hash_node_base_72bd { __r }
}

impl pointer_traits_6461 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_afbc) -> *mut __hash_node_base_afbc { __r }
}

impl pointer_traits_2b10 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_736b) -> *mut __hash_node_base_736b { __r }
}

impl pointer_traits_ee15 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9321) -> *mut __hash_node_base_9321 { __r }
}

impl pointer_traits_63ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_621a) -> *mut __hash_node_base_621a { __r }
}

impl pointer_traits_5033 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4a4c) -> *mut __hash_node_base_4a4c { __r }
}

impl pointer_traits_f550 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_00db) -> *mut __hash_node_base_00db { __r }
}

impl pointer_traits_9df8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_274b) -> *mut __hash_node_base_274b { __r }
}

impl pointer_traits_848d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_2d7e) -> *mut __hash_node_base_2d7e { __r }
}

impl pointer_traits_2dbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_347d) -> *mut __hash_node_base_347d { __r }
}

impl pointer_traits_4a03 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ce3c) -> *mut __hash_node_base_ce3c { __r }
}

impl pointer_traits_33bf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_39ca) -> *mut __hash_node_base_39ca { __r }
}

impl pointer_traits_0cbc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d7aa) -> *mut __hash_node_base_d7aa { __r }
}

impl pointer_traits_6960 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_49ad) -> *mut __hash_node_base_49ad { __r }
}

impl pointer_traits_9242 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1f8b) -> *mut __hash_node_base_1f8b { __r }
}

impl pointer_traits_89c0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c2fb) -> *mut __hash_node_base_c2fb { __r }
}

impl pointer_traits_0ac6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8a6b) -> *mut __hash_node_base_8a6b { __r }
}

impl pointer_traits_7075 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4466) -> *mut __hash_node_base_4466 { __r }
}

impl pointer_traits_c63f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_576a) -> *mut __hash_node_base_576a { __r }
}

impl pointer_traits_8d37 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_edbe) -> *mut __hash_node_base_edbe { __r }
}

impl pointer_traits_4288 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3395) -> *mut __hash_node_base_3395 { __r }
}

impl pointer_traits_1beb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e8f9) -> *mut __hash_node_base_e8f9 { __r }
}

impl pointer_traits_5932 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4b55) -> *mut __hash_node_base_4b55 { __r }
}

impl pointer_traits_a271 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8ca3) -> *mut __hash_node_base_8ca3 { __r }
}

impl pointer_traits_9070 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_197b) -> *mut __hash_node_base_197b { __r }
}

impl pointer_traits_f106 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8610) -> *mut __hash_node_base_8610 { __r }
}

impl pointer_traits_d6e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7ca1) -> *mut __hash_node_base_7ca1 { __r }
}

impl pointer_traits_5b6c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a64b) -> *mut __hash_node_base_a64b { __r }
}

impl pointer_traits_1fe6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d668) -> *mut __hash_node_base_d668 { __r }
}

impl pointer_traits_4b5a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8480) -> *mut __hash_node_base_8480 { __r }
}

impl pointer_traits_32df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b968) -> *mut __hash_node_base_b968 { __r }
}

impl pointer_traits_e85d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c47a) -> *mut __hash_node_base_c47a { __r }
}

impl pointer_traits_8719 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_90ec) -> *mut __hash_node_base_90ec { __r }
}

impl pointer_traits_bf13 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4850) -> *mut __hash_node_base_4850 { __r }
}

impl pointer_traits_4595 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7ba7) -> *mut __hash_node_base_7ba7 { __r }
}

impl pointer_traits_d5a1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_240e) -> *mut __hash_node_base_240e { __r }
}

impl pointer_traits_f779 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_972f) -> *mut __hash_node_base_972f { __r }
}

impl pointer_traits_9653 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4707) -> *mut __hash_node_base_4707 { __r }
}

impl pointer_traits_4076 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_343e) -> *mut __hash_node_base_343e { __r }
}

impl pointer_traits_688f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c8a3) -> *mut __hash_node_base_c8a3 { __r }
}

impl pointer_traits_c9af {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e959) -> *mut __hash_node_base_e959 { __r }
}

impl pointer_traits_dd78 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d268) -> *mut __hash_node_base_d268 { __r }
}

impl pointer_traits_16f3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d69b) -> *mut __hash_node_base_d69b { __r }
}

impl pointer_traits_677f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b990) -> *mut __hash_node_base_b990 { __r }
}

impl pointer_traits_d014 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7968) -> *mut __hash_node_base_7968 { __r }
}

impl pointer_traits_6aaa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3cb5) -> *mut __hash_node_base_3cb5 { __r }
}

impl pointer_traits_f409 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fafc) -> *mut __hash_node_base_fafc { __r }
}

impl pointer_traits_7b3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_075a) -> *mut __hash_node_base_075a { __r }
}

impl pointer_traits_0f56 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0a34) -> *mut __hash_node_base_0a34 { __r }
}

impl pointer_traits_04cd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ecac) -> *mut __hash_node_base_ecac { __r }
}

impl pointer_traits_0a03 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_83ab) -> *mut __hash_node_base_83ab { __r }
}

impl pointer_traits_a6e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8948) -> *mut __hash_node_base_8948 { __r }
}

impl pointer_traits_4e36 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c8c2) -> *mut __hash_node_base_c8c2 { __r }
}

impl pointer_traits_f371 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3bbe) -> *mut __hash_node_base_3bbe { __r }
}

impl pointer_traits_1d82 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fc49) -> *mut __hash_node_base_fc49 { __r }
}

impl pointer_traits_bee9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9739) -> *mut __hash_node_base_9739 { __r }
}

impl pointer_traits_0d31 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_32de) -> *mut __hash_node_base_32de { __r }
}

impl pointer_traits_a549 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_920d) -> *mut __hash_node_base_920d { __r }
}

impl pointer_traits_678e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_48e7) -> *mut __hash_node_base_48e7 { __r }
}

impl pointer_traits_24e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d7d3) -> *mut __hash_node_base_d7d3 { __r }
}

impl pointer_traits_9b97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1586) -> *mut __hash_node_base_1586 { __r }
}

impl pointer_traits_17e4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6f96) -> *mut __hash_node_base_6f96 { __r }
}

impl pointer_traits_81b5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0370) -> *mut __hash_node_base_0370 { __r }
}

impl pointer_traits_d2a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bd74) -> *mut __hash_node_base_bd74 { __r }
}

impl pointer_traits_a628 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5e1b) -> *mut __hash_node_base_5e1b { __r }
}

impl pointer_traits_9ff8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4bd9) -> *mut __hash_node_base_4bd9 { __r }
}

impl pointer_traits_82b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e528) -> *mut __hash_node_base_e528 { __r }
}

impl pointer_traits_0d3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8385) -> *mut __hash_node_base_8385 { __r }
}

impl pointer_traits_300f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7b51) -> *mut __hash_node_base_7b51 { __r }
}

impl pointer_traits_4bf4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c782) -> *mut __hash_node_base_c782 { __r }
}

impl pointer_traits_07d9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0df2) -> *mut __hash_node_base_0df2 { __r }
}

impl pointer_traits_060e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b21d) -> *mut __hash_node_base_b21d { __r }
}

impl pointer_traits_029f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_3f67) -> *mut __hash_node_base_3f67 { __r }
}

impl pointer_traits_4f1e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a917) -> *mut __hash_node_base_a917 { __r }
}

impl pointer_traits_48e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1928) -> *mut __hash_node_base_1928 { __r }
}

impl pointer_traits_a737 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_566a) -> *mut __hash_node_base_566a { __r }
}

impl pointer_traits_6d32 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_187c) -> *mut __hash_node_base_187c { __r }
}

impl pointer_traits_e0a9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_cd1f) -> *mut __hash_node_base_cd1f { __r }
}

impl pointer_traits_e7df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e199) -> *mut __hash_node_base_e199 { __r }
}

impl pointer_traits_2f64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9d25) -> *mut __hash_node_base_9d25 { __r }
}

impl pointer_traits_0a3d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_575d) -> *mut __hash_node_base_575d { __r }
}

impl pointer_traits_5b24 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7c32) -> *mut __hash_node_base_7c32 { __r }
}

impl pointer_traits_bc73 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a8e8) -> *mut __hash_node_base_a8e8 { __r }
}

impl pointer_traits_f9b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fade) -> *mut __hash_node_base_fade { __r }
}

impl pointer_traits_3bbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a3bc) -> *mut __hash_node_base_a3bc { __r }
}

impl pointer_traits_b9bb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4fd1) -> *mut __hash_node_base_4fd1 { __r }
}

impl pointer_traits_0683 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9e93) -> *mut __hash_node_base_9e93 { __r }
}

impl pointer_traits_727c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e1ce) -> *mut __hash_node_base_e1ce { __r }
}

impl pointer_traits_f173 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8a54) -> *mut __hash_node_base_8a54 { __r }
}

impl pointer_traits_a016 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f02a) -> *mut __hash_node_base_f02a { __r }
}

impl pointer_traits_855d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ef42) -> *mut __hash_node_base_ef42 { __r }
}

impl pointer_traits_bb1e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b5af) -> *mut __hash_node_base_b5af { __r }
}

impl pointer_traits_c019 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_812e) -> *mut __hash_node_base_812e { __r }
}

impl pointer_traits_b6c9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c9f8) -> *mut __hash_node_base_c9f8 { __r }
}

impl pointer_traits_bb0e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_751e) -> *mut __hash_node_base_751e { __r }
}

impl pointer_traits_76fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_12ee) -> *mut __hash_node_base_12ee { __r }
}

impl pointer_traits_d8e9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9eba) -> *mut __hash_node_base_9eba { __r }
}

impl pointer_traits_50e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d106) -> *mut __hash_node_base_d106 { __r }
}

impl pointer_traits_fae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9697) -> *mut __hash_node_base_9697 { __r }
}

impl pointer_traits_d70b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ddde) -> *mut __hash_node_base_ddde { __r }
}

impl pointer_traits_38af {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fdff) -> *mut __hash_node_base_fdff { __r }
}

impl pointer_traits_27b6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6e17) -> *mut __hash_node_base_6e17 { __r }
}

impl pointer_traits_0cb9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1fcb) -> *mut __hash_node_base_1fcb { __r }
}

impl pointer_traits_dbc9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_624e) -> *mut __hash_node_base_624e { __r }
}

impl pointer_traits_b1f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4c23) -> *mut __hash_node_base_4c23 { __r }
}

impl pointer_traits_db0d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_23a4) -> *mut __hash_node_base_23a4 { __r }
}

impl pointer_traits_3a4b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6dec) -> *mut __hash_node_base_6dec { __r }
}

impl pointer_traits_f933 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b91b) -> *mut __hash_node_base_b91b { __r }
}

impl pointer_traits_23a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_216b) -> *mut __hash_node_base_216b { __r }
}

impl pointer_traits_cb75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d89f) -> *mut __hash_node_base_d89f { __r }
}

impl pointer_traits_c0f3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_11ab) -> *mut __hash_node_base_11ab { __r }
}

impl pointer_traits_0c23 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b8d3) -> *mut __hash_node_base_b8d3 { __r }
}

impl pointer_traits_e0b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8d79) -> *mut __hash_node_base_8d79 { __r }
}

impl pointer_traits_650c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bb67) -> *mut __hash_node_base_bb67 { __r }
}

impl pointer_traits_c8df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b089) -> *mut __hash_node_base_b089 { __r }
}

impl pointer_traits_f769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __Cr___hash_node_base_a514_5a514) -> *mut __Cr___hash_node_base_a514_5a514 {
        __r
    }
}

impl pointer_traits_af82 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ed8e) -> *mut __hash_node_base_ed8e { __r }
}

impl pointer_traits_9f73 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7111) -> *mut __hash_node_base_7111 { __r }
}

impl pointer_traits_b68b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_be2e) -> *mut __hash_node_base_be2e { __r }
}

impl pointer_traits_8f2b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d2f5) -> *mut __hash_node_base_d2f5 { __r }
}

impl pointer_traits_fcbe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_215a) -> *mut __hash_node_base_215a { __r }
}

impl pointer_traits_9a8d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0443) -> *mut __hash_node_base_0443 { __r }
}

impl pointer_traits_b22a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4fdb) -> *mut __hash_node_base_4fdb { __r }
}

impl pointer_traits_705d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_eb0c) -> *mut __hash_node_base_eb0c { __r }
}

impl pointer_traits_ea45 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ad8e) -> *mut __hash_node_base_ad8e { __r }
}

impl pointer_traits_0794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6428) -> *mut __hash_node_base_6428 { __r }
}

impl pointer_traits_87c8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5c7a) -> *mut __hash_node_base_5c7a { __r }
}

impl pointer_traits_6c06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e612) -> *mut __hash_node_base_e612 { __r }
}

impl pointer_traits_d5b2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_44e6) -> *mut __hash_node_base_44e6 { __r }
}

impl pointer_traits_1e6d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_46a5) -> *mut __hash_node_base_46a5 { __r }
}

impl pointer_traits_9c64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_e37f) -> *mut __hash_node_base_e37f { __r }
}

impl pointer_traits_64f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bc70) -> *mut __hash_node_base_bc70 { __r }
}

impl pointer_traits_9ad6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a2c4) -> *mut __hash_node_base_a2c4 { __r }
}

impl pointer_traits_c17b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_279e) -> *mut __hash_node_base_279e { __r }
}

impl pointer_traits_6636 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_fb85) -> *mut __hash_node_base_fb85 { __r }
}

impl pointer_traits_1b84 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __Cr___hash_node_base_a514_fa514) -> *mut __Cr___hash_node_base_a514_fa514 {
        __r
    }
}

impl pointer_traits_134c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_03cf) -> *mut __hash_node_base_03cf { __r }
}

impl pointer_traits_4631 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a809) -> *mut __hash_node_base_a809 { __r }
}

impl pointer_traits_a34e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_de23) -> *mut __hash_node_base_de23 { __r }
}

impl pointer_traits_f678 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base___hash_node_string_void_ptr_pt_88639(
        __r: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_1b4c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_u32_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_9201 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f4a0) -> *mut __hash_node_base_f4a0 { __r }
}

impl pointer_traits_2866 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b790) -> *mut __hash_node_base_b790 { __r }
}

impl pointer_traits_9e12 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_2966 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_336e) -> *mut __hash_node_base_336e { __r }
}

impl pointer_traits_e8b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_28e0) -> *mut __hash_node_base_28e0 { __r }
}

impl pointer_traits_8c89 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_40d4) -> *mut __hash_node_base_40d4 { __r }
}

impl pointer_traits_9775 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1206) -> *mut __hash_node_base_1206 { __r }
}

impl pointer_traits_4bfc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_bf86) -> *mut __hash_node_base_bf86 { __r }
}

impl pointer_traits_3706 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4a58) -> *mut __hash_node_base_4a58 { __r }
}

impl pointer_traits_99fe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5474) -> *mut __hash_node_base_5474 { __r }
}

impl pointer_traits_acd1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_222c) -> *mut __hash_node_base_222c { __r }
}

impl pointer_traits_375a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f731) -> *mut __hash_node_base_f731 { __r }
}

impl pointer_traits_a40f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4974) -> *mut __hash_node_base_4974 { __r }
}

impl pointer_traits_a02d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_b9f7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4107) -> *mut __hash_node_base_4107 { __r }
}

impl pointer_traits_5f3d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_91b8) -> *mut __hash_node_base_91b8 { __r }
}

impl pointer_traits_7882 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_50f7) -> *mut __hash_node_base_50f7 { __r }
}

impl pointer_traits_ff6f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ce89) -> *mut __hash_node_base_ce89 { __r }
}

impl pointer_traits_dac1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c0bd) -> *mut __hash_node_base_c0bd { __r }
}

impl pointer_traits_87d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4589) -> *mut __hash_node_base_4589 { __r }
}

impl pointer_traits_7a25 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_c07d) -> *mut __hash_node_base_c07d { __r }
}

impl pointer_traits_02ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5dc5) -> *mut __hash_node_base_5dc5 { __r }
}

impl pointer_traits_ed4a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_d1f4) -> *mut __list_node_d1f4 { __r }
}

impl pointer_traits_effe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_2e71) -> *mut __list_node_2e71 { __r }
}

impl pointer_traits___list_node_u32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_u32_void_ptr) -> *mut __list_node_u32_void_ptr { __r }
}

impl pointer_traits___list_node_Request_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_Request_void_ptr) -> *mut __list_node_Request_void_ptr { __r }
}

impl pointer_traits___list_node_Bracket_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_Bracket_void_ptr) -> *mut __list_node_Bracket_void_ptr { __r }
}

impl pointer_traits_b387 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_BytecodeLabel_void_ptr) -> *mut __list_node_BytecodeLabel_void_ptr {
        __r
    }
}

impl pointer_traits___list_node_BFEntry_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_BFEntry_void_ptr) -> *mut __list_node_BFEntry_void_ptr { __r }
}

impl pointer_traits_9b51 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_Lookaround_ptr_void_ptr,
    ) -> *mut __list_node_Lookaround_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_8c62 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_EntryBuilder_void_ptr) -> *mut __list_node_EntryBuilder_void_ptr {
        __r
    }
}

impl pointer_traits_8c49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_4327) -> *mut __list_node_base_4327 { __r }
}

impl pointer_traits_63fb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_75da) -> *mut __list_node_base_75da { __r }
}

impl pointer_traits_3236 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_u32_void_ptr) -> *mut __list_node_base_u32_void_ptr { __r }
}

impl pointer_traits_1cae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_Request_void_ptr) -> *mut __list_node_base_Request_void_ptr {
        __r
    }
}

impl pointer_traits_3ffd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_Bracket_void_ptr) -> *mut __list_node_base_Bracket_void_ptr {
        __r
    }
}

impl pointer_traits_5ed9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_BytecodeLabel_void_ptr,
    ) -> *mut __list_node_base_BytecodeLabel_void_ptr {
        __r
    }
}

impl pointer_traits_81e6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_BFEntry_void_ptr) -> *mut __list_node_base_BFEntry_void_ptr {
        __r
    }
}

impl pointer_traits_60bf {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_Lookaround_ptr_void_ptr,
    ) -> *mut __list_node_base_Lookaround_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_219a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_EntryBuilder_void_ptr,
    ) -> *mut __list_node_base_EntryBuilder_void_ptr {
        __r
    }
}

impl pointer_traits_c7bc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_bool_allocator_bool,
    ) -> *mut __shared_ptr_emplace_bool_allocator_bool {
        __r
    }
}

impl pointer_traits_35c8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_dbc6) -> *mut __shared_ptr_emplace_dbc6 { __r }
}

impl pointer_traits_f42f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_d581) -> *mut __shared_ptr_emplace_d581 { __r }
}

impl pointer_traits_384a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_string_allocator_string,
    ) -> *mut __shared_ptr_emplace_string_allocator_string {
        __r
    }
}

impl pointer_traits_2fee {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    ) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
        __r
    }
}

impl pointer_traits_7eba {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
        __r
    }
}

impl pointer_traits_cf59 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_26cb,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
        __r
    }
}

impl pointer_traits_99f3 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
        __r
    }
}

impl pointer_traits_453d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
    ) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
        __r
    }
}

impl pointer_traits_df14 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Global_Value_b758,
    ) -> *mut __shared_ptr_emplace_Global_Value_b758 {
        __r
    }
}

impl pointer_traits_5e18 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    ) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        __r
    }
}

impl pointer_traits_7085 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_WasmStreaming_68c6,
    ) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
        __r
    }
}

impl pointer_traits_85f6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_19cc) -> *mut __shared_ptr_emplace_19cc { __r }
}

impl pointer_traits_b769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_8159) -> *mut __shared_ptr_emplace_8159 { __r }
}

impl pointer_traits_1d2c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_c0e1) -> *mut __shared_ptr_emplace_c0e1 { __r }
}

impl pointer_traits_f077 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_35ca) -> *mut __shared_ptr_emplace_35ca { __r }
}

impl pointer_traits_e37e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_8f17) -> *mut __shared_ptr_emplace_8f17 { __r }
}

impl pointer_traits_efa7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_00d4) -> *mut __shared_ptr_emplace_00d4 { __r }
}

impl pointer_traits_fa35 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Counters_allocator_Counters,
    ) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
        __r
    }
}

impl pointer_traits_6a5e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_05e3) -> *mut __shared_ptr_emplace_05e3 { __r }
}

impl pointer_traits_6052 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_0df9) -> *mut __shared_ptr_emplace_0df9 { __r }
}

impl pointer_traits_a307 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_52b4) -> *mut __shared_ptr_emplace_52b4 { __r }
}

impl pointer_traits_3f71 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_3dd8) -> *mut __shared_ptr_emplace_3dd8 { __r }
}

impl pointer_traits_f358 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    ) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
        __r
    }
}

impl pointer_traits_f78f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
    ) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
        __r
    }
}

impl pointer_traits_edf9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_3784) -> *mut __shared_ptr_emplace_3784 { __r }
}

impl pointer_traits_2a64 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_SectionBuffer_f433,
    ) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
        __r
    }
}

impl pointer_traits_2708 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    ) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
        __r
    }
}

impl pointer_traits_39b2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_65ea) -> *mut __shared_ptr_emplace_65ea { __r }
}

impl pointer_traits_cfb2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_9d0a) -> *mut __shared_ptr_emplace_9d0a { __r }
}

impl __Cr_pointer_traits_6895_16895 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_ecb4) -> *mut __shared_ptr_emplace_ecb4 { __r }
}

impl pointer_traits_92ee {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
    ) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
        __r
    }
}

impl pointer_traits_6e95 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_2614) -> *mut __shared_ptr_emplace_2614 { __r }
}

impl pointer_traits_7a9f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_InjectedScript_02af,
    ) -> *mut __shared_ptr_emplace_InjectedScript_02af {
        __r
    }
}

impl pointer_traits_30de {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    ) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
        __r
    }
}

impl pointer_traits_9763 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_6989) -> *mut __shared_ptr_emplace_6989 { __r }
}

impl pointer_traits_043f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
    ) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
        __r
    }
}

impl pointer_traits_5375 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_i8_ptr_822f) -> *mut __shared_ptr_pointer_i8_ptr_822f {
        __r
    }
}

impl pointer_traits_7770 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_62d0) -> *mut __shared_ptr_pointer_62d0 { __r }
}

impl pointer_traits_7b8e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_0a70) -> *mut __shared_ptr_pointer_0a70 { __r }
}

impl pointer_traits_52a1 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Collator_ptr_0828,
    ) -> *mut __shared_ptr_pointer_Collator_ptr_0828 {
        __r
    }
}

impl pointer_traits_4181 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_71ef) -> *mut __shared_ptr_pointer_71ef { __r }
}

impl pointer_traits_55b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_a244) -> *mut __shared_ptr_pointer_a244 { __r }
}

impl pointer_traits_be8a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Locale_ptr_4ded,
    ) -> *mut __shared_ptr_pointer_Locale_ptr_4ded {
        __r
    }
}

impl pointer_traits_764a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_9833) -> *mut __shared_ptr_pointer_9833 { __r }
}

impl pointer_traits_e409 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_8991) -> *mut __shared_ptr_pointer_8991 { __r }
}

impl pointer_traits_609c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
    ) -> *mut __shared_ptr_pointer_vector_u8_ptr_2732 {
        __r
    }
}

impl pointer_traits_ecfe {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Duration_ptr_5809,
    ) -> *mut __shared_ptr_pointer_Duration_ptr_5809 {
        __r
    }
}

impl pointer_traits_8ce5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Instant_ptr_822d,
    ) -> *mut __shared_ptr_pointer_Instant_ptr_822d {
        __r
    }
}

impl pointer_traits_2bcb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
    ) -> *mut __shared_ptr_pointer_PlainDate_ptr_93a6 {
        __r
    }
}

impl pointer_traits_5db4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_7b24) -> *mut __shared_ptr_pointer_7b24 { __r }
}

impl pointer_traits_c489 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_d801) -> *mut __shared_ptr_pointer_d801 { __r }
}

impl pointer_traits_bfd4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
    ) -> *mut __shared_ptr_pointer_PlainTime_ptr_8013 {
        __r
    }
}

impl pointer_traits_3365 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_97fc) -> *mut __shared_ptr_pointer_97fc { __r }
}

impl pointer_traits_dd0c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_2e3b) -> *mut __shared_ptr_pointer_2e3b { __r }
}

impl pointer_traits_14c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_91e1) -> *mut __shared_ptr_pointer_91e1 { __r }
}

impl pointer_traits_6ca1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_3e14) -> *mut __shared_ptr_pointer_3e14 { __r }
}

impl pointer_traits_1e94 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
    ) -> *mut __shared_ptr_pointer_BackingStore_ptr_3c1f {
        __r
    }
}

impl pointer_traits_1116 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_099a) -> *mut __shared_ptr_pointer_099a { __r }
}

impl pointer_traits_6b14 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Coverage_ptr_c6c3,
    ) -> *mut __shared_ptr_pointer_Coverage_ptr_c6c3 {
        __r
    }
}

impl pointer_traits_71f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f6b5) -> *mut __shared_ptr_pointer_f6b5 { __r }
}

impl pointer_traits_2161 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ac3c) -> *mut __shared_ptr_pointer_ac3c { __r }
}

impl pointer_traits_ca42 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
    ) -> *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b {
        __r
    }
}

impl pointer_traits_2398 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
    ) -> *mut __shared_ptr_pointer_FastApiData_ptr_b585 {
        __r
    }
}

impl __Cr_pointer_traits_2739_52739 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
    ) -> *mut __shared_ptr_pointer_NativeModule_ptr_a4b4 {
        __r
    }
}

impl pointer_traits_ae75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5c71) -> *mut __shared_ptr_pointer_5c71 { __r }
}

impl pointer_traits_d783 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_32eb) -> *mut __shared_ptr_pointer_32eb { __r }
}

impl pointer_traits_1103 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_3555) -> *mut __shared_ptr_pointer_3555 { __r }
}

impl pointer_traits_d494 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_42e5) -> *mut __shared_ptr_pointer_42e5 { __r }
}

impl pointer_traits_6fcb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_001c) -> *mut __shared_ptr_pointer_001c { __r }
}

impl pointer_traits_2d60 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_c37f) -> *mut __shared_ptr_pointer_c37f { __r }
}

impl pointer_traits_50bf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ecfa) -> *mut __shared_ptr_pointer_ecfa { __r }
}

impl pointer_traits_0277 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_7016) -> *mut __shared_ptr_pointer_7016 { __r }
}

impl pointer_traits_767a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
    ) -> *mut __shared_ptr_pointer_CancelToken_ptr_aa3d {
        __r
    }
}

impl pointer_traits_f7f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_8da1) -> *mut __shared_ptr_pointer_8da1 { __r }
}

impl pointer_traits_092c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_d3b9) -> *mut __shared_ptr_pointer_d3b9 { __r }
}

impl pointer_traits___tree_node_u16_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_u16_void_ptr { __r }
}

impl pointer_traits_d724 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
    ) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_62cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3144) -> *mut __tree_node_3144 { __r }
}

impl pointer_traits_0941 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_Block_ptr_void_ptr,
    ) -> *mut __tree_node_const_Block_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_8395 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
    ) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_9a39 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_WeakCallbackItem_void_ptr,
    ) -> *mut __tree_node_WeakCallbackItem_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_i32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_i32_void_ptr) -> *mut __tree_node_i32_void_ptr { __r }
}

impl pointer_traits_6a5b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1f21) -> *mut __tree_node_1f21 { __r }
}

impl pointer_traits_106e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8e2d) -> *mut __tree_node_8e2d { __r }
}

impl pointer_traits_d919 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b1f7) -> *mut __tree_node_b1f7 { __r }
}

impl pointer_traits_722d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c9a1) -> *mut __tree_node_c9a1 { __r }
}

impl pointer_traits_49f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b6f5) -> *mut __tree_node_b6f5 { __r }
}

impl pointer_traits_8e42 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a337) -> *mut __tree_node_a337 { __r }
}

impl pointer_traits_cdf1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a66a) -> *mut __tree_node_a66a { __r }
}

impl __Cr_pointer_traits_89f2_f89f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d3eb) -> *mut __tree_node_d3eb { __r }
}

impl pointer_traits_ed28 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_f64_u32_void_ptr,
    ) -> *mut __tree_node___value_type_f64_u32_void_ptr {
        __r
    }
}

impl pointer_traits_74fc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_53ab) -> *mut __tree_node_53ab { __r }
}

impl pointer_traits_f440 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_cc8f) -> *mut __tree_node_cc8f { __r }
}

impl pointer_traits_18b7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        __r
    }
}

impl pointer_traits_0a5d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_84b9) -> *mut __tree_node_84b9 { __r }
}

impl pointer_traits_5105 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_11e7) -> *mut __tree_node_11e7 { __r }
}

impl pointer_traits_9576 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6134) -> *mut __tree_node_6134 { __r }
}

impl pointer_traits_4ed9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f713) -> *mut __tree_node_f713 { __r }
}

impl pointer_traits_560a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_59ea) -> *mut __tree_node_59ea { __r }
}

impl pointer_traits_4515 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ebeb) -> *mut __tree_node_ebeb { __r }
}

impl pointer_traits_b796 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b798) -> *mut __tree_node_b798 { __r }
}

impl pointer_traits_b2e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3004) -> *mut __tree_node_3004 { __r }
}

impl pointer_traits_f1ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d1ff) -> *mut __tree_node_d1ff { __r }
}

impl pointer_traits_7148 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_48d6) -> *mut __tree_node_48d6 { __r }
}

impl pointer_traits_8dfe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_732c) -> *mut __tree_node_732c { __r }
}

impl pointer_traits_a7e0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5666) -> *mut __tree_node_5666 { __r }
}

impl pointer_traits_53ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_24fd) -> *mut __tree_node_24fd { __r }
}

impl pointer_traits_c5d0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8be6) -> *mut __tree_node_8be6 { __r }
}

impl pointer_traits_cc67 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1ad7) -> *mut __tree_node_1ad7 { __r }
}

impl pointer_traits_229d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9c0f) -> *mut __tree_node_9c0f { __r }
}

impl pointer_traits_e0d4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_05fb) -> *mut __tree_node_05fb { __r }
}

impl pointer_traits_23ac {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4ae9) -> *mut __tree_node_4ae9 { __r }
}

impl pointer_traits_7f42 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b17c) -> *mut __tree_node_b17c { __r }
}

impl pointer_traits_e107 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_7b5e) -> *mut __tree_node_7b5e { __r }
}

impl pointer_traits_9b7d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8aee) -> *mut __tree_node_8aee { __r }
}

impl pointer_traits_fe5d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0dde) -> *mut __tree_node_0dde { __r }
}

impl pointer_traits_b7c1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3008) -> *mut __tree_node_3008 { __r }
}

impl pointer_traits_2d7d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5333) -> *mut __tree_node_5333 { __r }
}

impl pointer_traits_b347 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6ae1) -> *mut __tree_node_6ae1 { __r }
}

impl pointer_traits_4f9e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a56f) -> *mut __tree_node_a56f { __r }
}

impl pointer_traits_3a87 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b63b) -> *mut __tree_node_b63b { __r }
}

impl pointer_traits_7a08 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_7f6d_ref_114e7(__r: *mut __tree_node_7f6d) -> *mut __tree_node_7f6d {
        __r
    }
}

impl pointer_traits_635c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_dafc) -> *mut __tree_node_dafc { __r }
}

impl pointer_traits_ea60 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_efc7) -> *mut __tree_node_efc7 { __r }
}

impl pointer_traits_c9c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8f77) -> *mut __tree_node_8f77 { __r }
}

impl pointer_traits_caf2 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_2ade_ref_404f3(__r: *mut __tree_node_2ade) -> *mut __tree_node_2ade {
        __r
    }
}

impl pointer_traits_46eb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8b9f) -> *mut __tree_node_8b9f { __r }
}

impl pointer_traits_8a15 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a0cb) -> *mut __tree_node_a0cb { __r }
}

impl pointer_traits_940b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_73e4) -> *mut __tree_node_73e4 { __r }
}

impl pointer_traits_914b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u8_u8_void_ptr,
    ) -> *mut __tree_node___value_type_u8_u8_void_ptr {
        __r
    }
}

impl pointer_traits_9993 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_bool_void_ptr,
    ) -> *mut __tree_node___value_type_u32_bool_void_ptr {
        __r
    }
}

impl pointer_traits_fa3e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        __r
    }
}

impl pointer_traits_abca {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_string_void_ptr,
    ) -> *mut __tree_node___value_type_u32_string_void_ptr {
        __r
    }
}

impl pointer_traits_633e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0184) -> *mut __tree_node_0184 { __r }
}

impl pointer_traits_add3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9f1a) -> *mut __tree_node_9f1a { __r }
}

impl pointer_traits_bb33 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0f1e) -> *mut __tree_node_0f1e { __r }
}

impl pointer_traits_060b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_u32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        __r
    }
}

impl pointer_traits_5202 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ae1d) -> *mut __tree_node_ae1d { __r }
}

impl pointer_traits_2223 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3baf) -> *mut __tree_node_3baf { __r }
}

impl pointer_traits_7d8c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6d9e) -> *mut __tree_node_6d9e { __r }
}

impl pointer_traits_2a1d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_36ca) -> *mut __tree_node_36ca { __r }
}

impl pointer_traits_7a04 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_97ae) -> *mut __tree_node_97ae { __r }
}

impl pointer_traits_e6a3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6a12) -> *mut __tree_node_6a12 { __r }
}

impl pointer_traits_9859 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_fa79) -> *mut __tree_node_fa79 { __r }
}

impl pointer_traits_a812 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e1ab) -> *mut __tree_node_e1ab { __r }
}

impl pointer_traits_52bd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_usize_i32_void_ptr,
    ) -> *mut __tree_node___value_type_usize_i32_void_ptr {
        __r
    }
}

impl pointer_traits_a8d1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9cf2) -> *mut __tree_node_9cf2 { __r }
}

impl pointer_traits_2fc8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_43a7) -> *mut __tree_node_43a7 { __r }
}

impl pointer_traits_51a6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f73a) -> *mut __tree_node_f73a { __r }
}

impl pointer_traits_8058 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_usize_u32_void_ptr,
    ) -> *mut __tree_node___value_type_usize_u32_void_ptr {
        __r
    }
}

impl pointer_traits_8ebd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5714) -> *mut __tree_node_5714 { __r }
}

impl pointer_traits_3bd4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_66eb) -> *mut __tree_node_66eb { __r }
}

impl pointer_traits_2189 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b2bc) -> *mut __tree_node_b2bc { __r }
}

impl pointer_traits_7e54 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8e5b) -> *mut __tree_node_8e5b { __r }
}

impl pointer_traits_d403 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_93b1) -> *mut __tree_node_93b1 { __r }
}

impl pointer_traits_2c22 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c255) -> *mut __tree_node_c255 { __r }
}

impl pointer_traits_a8a2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bafa) -> *mut __tree_node_bafa { __r }
}

impl pointer_traits_efb8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_117c) -> *mut __tree_node_117c { __r }
}

impl pointer_traits_efda {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6270) -> *mut __tree_node_6270 { __r }
}

impl pointer_traits_9ab1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_77c2) -> *mut __tree_node_77c2 { __r }
}

impl pointer_traits_bcd6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_81d7) -> *mut __tree_node_81d7 { __r }
}

impl pointer_traits_66ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_adf4) -> *mut __tree_node_adf4 { __r }
}

impl pointer_traits_bd24 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5033) -> *mut __tree_node_5033 { __r }
}

impl pointer_traits_3071 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_eb0c) -> *mut __tree_node_eb0c { __r }
}

impl pointer_traits_3220 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_651f) -> *mut __tree_node_651f { __r }
}

impl pointer_traits_26b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_44d3) -> *mut __tree_node_44d3 { __r }
}

impl pointer_traits_2e49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_954c) -> *mut __tree_node_954c { __r }
}

impl pointer_traits_00cb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_73f1) -> *mut __tree_node_73f1 { __r }
}

impl pointer_traits_70fe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3bdf) -> *mut __tree_node_3bdf { __r }
}

impl pointer_traits_bb97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ba8e) -> *mut __tree_node_ba8e { __r }
}

impl pointer_traits_3eab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5e68) -> *mut __tree_node_5e68 { __r }
}

impl pointer_traits_4769 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a021) -> *mut __tree_node_a021 { __r }
}

impl pointer_traits_0af0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3428) -> *mut __tree_node_3428 { __r }
}

impl pointer_traits_2bae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bd7b) -> *mut __tree_node_bd7b { __r }
}

impl pointer_traits_937e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_47e4) -> *mut __tree_node_47e4 { __r }
}

impl pointer_traits_5da7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2807) -> *mut __tree_node_2807 { __r }
}

impl pointer_traits_e1e3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d1cc) -> *mut __tree_node_d1cc { __r }
}

impl pointer_traits_ad90 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2cbb) -> *mut __tree_node_2cbb { __r }
}

impl pointer_traits_de7f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_084e) -> *mut __tree_node_084e { __r }
}

impl pointer_traits_869c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_384f) -> *mut __tree_node_384f { __r }
}

impl __Cr_pointer_traits_6895_46895 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_967c) -> *mut __tree_node_967c { __r }
}

impl pointer_traits_da47 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_685b) -> *mut __tree_node_685b { __r }
}

impl pointer_traits_d512 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_00c2) -> *mut __tree_node_00c2 { __r }
}

impl pointer_traits_c313 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f711) -> *mut __tree_node_f711 { __r }
}

impl pointer_traits_522b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e44b) -> *mut __tree_node_e44b { __r }
}

impl pointer_traits_e2ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f220) -> *mut __tree_node_f220 { __r }
}

impl pointer_traits_8bbb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_47d6) -> *mut __tree_node_47d6 { __r }
}

impl pointer_traits_154b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d317) -> *mut __tree_node_d317 { __r }
}

impl pointer_traits_8d99 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d506) -> *mut __tree_node_d506 { __r }
}

impl pointer_traits_42d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8291) -> *mut __tree_node_8291 { __r }
}

impl pointer_traits_726a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b09d) -> *mut __tree_node_b09d { __r }
}

impl pointer_traits_81d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bb96) -> *mut __tree_node_bb96 { __r }
}

impl pointer_traits_c6ef {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8293) -> *mut __tree_node_8293 { __r }
}

impl pointer_traits_d794 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1af7) -> *mut __tree_node_1af7 { __r }
}

impl pointer_traits_1f3b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_817c) -> *mut __tree_node_817c { __r }
}

impl pointer_traits_b591 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_97bc) -> *mut __tree_node_97bc { __r }
}

impl pointer_traits_c761 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_bc6c) -> *mut __tree_node_bc6c { __r }
}

impl pointer_traits_c132 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4a0d) -> *mut __tree_node_4a0d { __r }
}

impl pointer_traits_b1fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_daaa) -> *mut __tree_node_daaa { __r }
}

impl pointer_traits_6838 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d314) -> *mut __tree_node_d314 { __r }
}

impl pointer_traits_b6f9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a2d9) -> *mut __tree_node_a2d9 { __r }
}

impl pointer_traits_f8f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_9127) -> *mut __tree_node_9127 { __r }
}

impl pointer_traits_0b75 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e851) -> *mut __tree_node_e851 { __r }
}

impl pointer_traits_27bc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b6a4) -> *mut __tree_node_b6a4 { __r }
}

impl pointer_traits_93e8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2b94) -> *mut __tree_node_2b94 { __r }
}

impl pointer_traits_8dd1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3e1f) -> *mut __tree_node_3e1f { __r }
}

impl pointer_traits_53d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_020e) -> *mut __tree_node_020e { __r }
}

impl pointer_traits_5058 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
    ) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
        __r: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        __r
    }
}

impl pointer_traits_f82d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_string_view_void_ptr) -> *mut __tree_node_string_view_void_ptr {
        __r
    }
}

impl pointer_traits_7918 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
    ) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_u32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u32_void_ptr) -> *mut __tree_node_u32_void_ptr { __r }
}

impl pointer_traits___tree_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_usize_void_ptr) -> *mut __tree_node_usize_void_ptr { __r }
}

impl pointer_traits_42b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_AddressRegion_void_ptr) -> *mut __tree_node_AddressRegion_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_Builtin_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Builtin_void_ptr) -> *mut __tree_node_Builtin_void_ptr { __r }
}

impl pointer_traits_0f86 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ElementsKind_void_ptr) -> *mut __tree_node_ElementsKind_void_ptr {
        __r
    }
}

impl pointer_traits_aec3 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_Handle_SourceTextModule_void_ptr,
    ) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_b157e,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
        __r
    }
}

impl __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
    ) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
        __r
    }
}

impl pointer_traits_9307 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_Tagged_AccessorPair_void_ptr,
    ) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
        __r
    }
}

impl pointer_traits_38ee {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Variable_ptr_void_ptr) -> *mut __tree_node_Variable_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_3a61 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Impl_ptr_void_ptr) -> *mut __tree_node_Impl_ptr_void_ptr { __r }
}

impl pointer_traits_a789 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_InstructionOperand_void_ptr,
    ) -> *mut __tree_node_InstructionOperand_void_ptr {
        __r
    }
}

impl pointer_traits_3932 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Candidate_void_ptr) -> *mut __tree_node_Candidate_void_ptr { __r }
}

impl pointer_traits_57f8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_LiveRange_ptr_void_ptr) -> *mut __tree_node_LiveRange_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_fb41 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Node_ptr_void_ptr) -> *mut __tree_node_Node_ptr_void_ptr { __r }
}

impl pointer_traits_8b9e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_RpoNumber_void_ptr) -> *mut __tree_node_RpoNumber_void_ptr { __r }
}

impl pointer_traits___tree_node_OpIndex_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_OpIndex_void_ptr) -> *mut __tree_node_OpIndex_void_ptr { __r }
}

impl pointer_traits_034b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    ) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
        __r
    }
}

impl pointer_traits_3042 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_BasicBlock_ptr_void_ptr,
    ) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_58da {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
    ) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_4e04 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_PropertyKey_void_ptr) -> *mut __tree_node_PropertyKey_void_ptr {
        __r
    }
}

impl pointer_traits_d6d9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ValueNode_ptr_void_ptr) -> *mut __tree_node_ValueNode_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_b9f2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_String16_void_ptr) -> *mut __tree_node_String16_void_ptr { __r }
}

impl pointer_traits_f2d2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_void_ptr_void_ptr) -> *mut __tree_node_void_ptr_void_ptr { __r }
}

impl pointer_traits_d245 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_f64_unique_ptr_Task) -> *mut pair_const_f64_unique_ptr_Task { __r }
}

impl pointer_traits_pair_const_f64_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_f64_u32) -> *mut pair_const_f64_u32 { __r }
}

impl pointer_traits_pair_const_i32_OsrScopeState_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_OsrScopeState) -> *mut pair_const_i32_OsrScopeState { __r }
}

impl pointer_traits_pair_const_i32_Segment_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Segment) -> *mut pair_const_i32_Segment { __r }
}

impl pointer_traits_pair_const_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_i32) -> *mut pair_const_i32_i32 { __r }
}

impl pointer_traits_b455 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_de31) -> *mut pair_const_i32_de31 { __r }
}

impl pointer_traits_pair_const_i32_set_Builtin_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_set_Builtin) -> *mut pair_const_i32_set_Builtin { __r }
}

impl pointer_traits_f43b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_3936) -> *mut pair_const_i32_3936 { __r }
}

impl pointer_traits_5c1a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_6dc7) -> *mut pair_const_i32_6dc7 { __r }
}

impl pointer_traits_c4eb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_8970) -> *mut pair_const_i32_8970 { __r }
}

impl pointer_traits_9704 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ee60) -> *mut pair_const_i32_ee60 { __r }
}

impl pointer_traits_d24f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_unordered_set_i32) -> *mut pair_const_i32_unordered_set_i32 {
        __r
    }
}

impl pointer_traits_pair_const_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_vector_i32) -> *mut pair_const_i32_vector_i32 { __r }
}

impl pointer_traits_47f4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ProfileStackTrace) -> *mut pair_const_i32_ProfileStackTrace {
        __r
    }
}

impl pointer_traits_00ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_vector_Sampler_ptr) -> *mut pair_const_i32_vector_Sampler_ptr {
        __r
    }
}

impl pointer_traits_b830 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_3b35) -> *mut pair_const_i32_3b35 { __r }
}

impl pointer_traits_7a6f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_534b) -> *mut pair_const_i32_534b { __r }
}

impl pointer_traits_pair_const_i32_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_usize) -> *mut pair_const_i32_usize { __r }
}

impl pointer_traits_pair_const_i32_Global_Value_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Global_Value) -> *mut pair_const_i32_Global_Value { __r }
}

impl pointer_traits_c9c7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_71f1) -> *mut pair_const_i32_71f1 { __r }
}

impl pointer_traits_08e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_SmallVector_i32_32) -> *mut pair_const_i32_SmallVector_i32_32 {
        __r
    }
}

impl pointer_traits_pair_const_i32_ScriptData_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ScriptData) -> *mut pair_const_i32_ScriptData { __r }
}

impl pointer_traits_pair_const_i32_Handle_Object_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_Object) -> *mut pair_const_i32_Handle_Object { __r }
}

impl pointer_traits_9621 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_ScopeInfo) -> *mut pair_const_i32_Handle_ScopeInfo { __r }
}

impl pointer_traits_pair_const_i32_Handle_Script_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Handle_Script) -> *mut pair_const_i32_Handle_Script { __r }
}

impl pointer_traits_pair_const_i32_JumpInfo_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_JumpInfo) -> *mut pair_const_i32_JumpInfo { __r }
}

impl pointer_traits_3d4e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Tagged_ScopeInfo) -> *mut pair_const_i32_Tagged_ScopeInfo { __r }
}

impl pointer_traits_5d69 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_5ad5) -> *mut pair_const_i32_5ad5 { __r }
}

impl pointer_traits_6bb0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_BasicBlock_ptr) -> *mut pair_const_i32_BasicBlock_ptr { __r }
}

impl pointer_traits_0c45 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Environment_ptr) -> *mut pair_const_i32_Environment_ptr { __r }
}

impl pointer_traits_c978 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_i32_InductionVariable_ptr,
    ) -> *mut pair_const_i32_InductionVariable_ptr {
        __r
    }
}

impl __Cr_pointer_traits_89f2_989f2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_i32_ScheduleGraphNode_ptr,
    ) -> *mut pair_const_i32_ScheduleGraphNode_ptr {
        __r
    }
}

impl pointer_traits_pair_const_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Node_ptr) -> *mut pair_const_i32_Node_ptr { __r }
}

impl pointer_traits_276b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_PhiMapValue_ptr) -> *mut pair_const_i32_PhiMapValue_ptr { __r }
}

impl pointer_traits_e4ce {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_5d17) -> *mut pair_const_i32_5d17 { __r }
}

impl pointer_traits_pair_const_i32_Variable_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Variable) -> *mut pair_const_i32_Variable { __r }
}

impl pointer_traits_801a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_ContextScopeInfo) -> *mut pair_const_i32_ContextScopeInfo { __r }
}

impl pointer_traits_b801 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Int32Constant_ptr) -> *mut pair_const_i32_Int32Constant_ptr {
        __r
    }
}

impl pointer_traits_06f5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_SmiConstant_ptr) -> *mut pair_const_i32_SmiConstant_ptr { __r }
}

impl pointer_traits_1e1b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_7628) -> *mut pair_const_i32_7628 { __r }
}

impl pointer_traits_pair_const_i32_String16_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_String16) -> *mut pair_const_i32_String16 { __r }
}

impl pointer_traits_d39c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_PerContextData) -> *mut pair_const_i32_PerContextData { __r }
}

impl pointer_traits_c583 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_cd36) -> *mut pair_const_i32_cd36 { __r }
}

impl pointer_traits_pair_const_i32_V8DebuggerId_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_V8DebuggerId) -> *mut pair_const_i32_V8DebuggerId { __r }
}

impl pointer_traits_219c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_isize_649c) -> *mut pair_const_isize_649c { __r }
}

impl pointer_traits_pair_const_isize_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_isize_Node_ptr) -> *mut pair_const_isize_Node_ptr { __r }
}

impl pointer_traits_3424 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_isize_IntPtrConstant_ptr,
    ) -> *mut pair_const_isize_IntPtrConstant_ptr {
        __r
    }
}

impl pointer_traits_f182 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_i8_Node_ptr) -> *mut pair_const_pair_i32_i8_Node_ptr { __r }
}

impl pointer_traits_pair_const_pair_i32_i32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_i32_i32) -> *mut pair_const_pair_i32_i32_i32 { __r }
}

impl pointer_traits_1481 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_String16_f64) -> *mut pair_const_pair_i32_String16_f64 {
        __r
    }
}

impl pointer_traits_5a01 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_i32_String16_i32) -> *mut pair_const_pair_i32_String16_i32 {
        __r
    }
}

impl pointer_traits_ae49 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_isize_i8_Node_ptr) -> *mut pair_const_pair_isize_i8_Node_ptr {
        __r
    }
}

impl pointer_traits_74da {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_pair_usize_usize_u32) -> *mut pair_const_pair_usize_usize_u32 { __r }
}

impl pointer_traits_f4aa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_fa6c) -> *mut pair_fa6c { __r }
}

impl pointer_traits_36c6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_MeasureUnit) -> *mut pair_const_string_MeasureUnit { __r }
}

impl pointer_traits_pair_const_string_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_i32) -> *mut pair_const_string_i32 { __r }
}

impl pointer_traits_2c7f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_pair_usize_usize) -> *mut pair_const_string_pair_usize_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_dfeec(
        __r: *mut pair_const_string_string,
    ) -> *mut pair_const_string_string {
        __r
    }
}

impl pointer_traits_420f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_string_unique_ptr_Calendar,
    ) -> *mut pair_const_string_unique_ptr_Calendar {
        __r
    }
}

impl pointer_traits_6d9a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_d470) -> *mut pair_const_string_d470 { __r }
}

impl pointer_traits_cdf7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_efc8) -> *mut pair_const_string_efc8 { __r }
}

impl pointer_traits_2679 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_vector_Flag_ptr) -> *mut pair_const_string_vector_Flag_ptr {
        __r
    }
}

impl pointer_traits_pair_const_string_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_usize_ref_80e27(
        __r: *mut pair_const_string_usize,
    ) -> *mut pair_const_string_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_Builtin_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Builtin) -> *mut pair_const_string_Builtin { __r }
}

impl pointer_traits_6044 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_OrderedStats) -> *mut pair_const_string_OrderedStats { __r }
}

impl pointer_traits_pair_const_string_PhaseStats_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_PhaseStats) -> *mut pair_const_string_PhaseStats { __r }
}

impl pointer_traits_d263 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_InstanceType) -> *mut pair_const_string_InstanceType { __r }
}

impl pointer_traits_a694 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f7aa) -> *mut pair_f7aa { __r }
}

impl pointer_traits_pair_const_u32_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_bool) -> *mut pair_const_u32_bool { __r }
}

impl pointer_traits_pair_const_u32_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_string) -> *mut pair_const_u32_string { __r }
}

impl pointer_traits_5918 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_pair_u32_u8) -> *mut pair_const_u32_vector_pair_u32_u8 {
        __r
    }
}

impl pointer_traits_c60e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_6641) -> *mut pair_const_u32_6641 { __r }
}

impl pointer_traits_pair_const_u32_vector_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_u32) -> *mut pair_const_u32_vector_u32 { __r }
}

impl pointer_traits_0667 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_u32_vector_UniqueArray_i8,
    ) -> *mut pair_const_u32_vector_UniqueArray_i8 {
        __r
    }
}

impl pointer_traits_pair_const_u32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_u32) -> *mut pair_const_u32_u32 { __r }
}

impl pointer_traits_pair_const_u32_usize_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_usize_ptr) -> *mut pair_const_u32_usize_ptr { __r }
}

impl pointer_traits_2416 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_e47d) -> *mut pair_const_u32_e47d { __r }
}

impl pointer_traits_dbc4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_47c0) -> *mut pair_const_u32_47c0 { __r }
}

impl pointer_traits_99f4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_acfb) -> *mut pair_const_u32_acfb { __r }
}

impl pointer_traits_4951 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_NodeObservation_ptr) -> *mut pair_const_u32_NodeObservation_ptr {
        __r
    }
}

impl pointer_traits_pair_const_u32_State_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_State) -> *mut pair_const_u32_State { __r }
}

impl pointer_traits_8c7c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_VirtualObject_ptr) -> *mut pair_const_u32_VirtualObject_ptr {
        __r
    }
}

impl pointer_traits_8555 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_Uint32Constant_ptr) -> *mut pair_const_u32_Uint32Constant_ptr {
        __r
    }
}

impl pointer_traits_pair_const_u32_MovableLabel_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_MovableLabel) -> *mut pair_const_u32_MovableLabel { __r }
}

impl pointer_traits_pair_const_u32_NameMap_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_NameMap) -> *mut pair_const_u32_NameMap { __r }
}

impl pointer_traits_7886 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_u32_FunctionTypeFeedback,
    ) -> *mut pair_const_u32_FunctionTypeFeedback {
        __r
    }
}

impl pointer_traits_pair_const_u32_WireBytesRef_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_WireBytesRef) -> *mut pair_const_u32_WireBytesRef { __r }
}

impl pointer_traits_651d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_const_u8_ptr) -> *mut pair_const_usize_const_u8_ptr { __r }
}

impl pointer_traits_036e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_const_u16_ptr) -> *mut pair_const_usize_const_u16_ptr { __r }
}

impl pointer_traits_pair_const_usize_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_i32) -> *mut pair_const_usize_i32 { __r }
}

impl pointer_traits_584f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_unique_ptr_i8_array,
    ) -> *mut pair_const_usize_unique_ptr_i8_array {
        __r
    }
}

impl pointer_traits_6e43 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_013f) -> *mut pair_const_usize_013f { __r }
}

impl pointer_traits_9bdd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_unique_ptr_WasmCode,
    ) -> *mut pair_const_usize_unique_ptr_WasmCode {
        __r
    }
}

impl pointer_traits_08fd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_vector_usize) -> *mut pair_const_usize_vector_usize { __r }
}

impl pointer_traits_34ad {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_418c) -> *mut pair_const_usize_418c { __r }
}

impl pointer_traits_pair_const_usize_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_u32) -> *mut pair_const_usize_u32 { __r }
}

impl pointer_traits_baae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_Global_Context) -> *mut pair_const_usize_Global_Context { __r }
}

impl pointer_traits_pair_const_usize_RangeStack_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_RangeStack) -> *mut pair_const_usize_RangeStack { __r }
}

impl pointer_traits_42a9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_Cancelable_ptr) -> *mut pair_const_usize_Cancelable_ptr { __r }
}

impl pointer_traits_d6c0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_CodeEntryMapInfo) -> *mut pair_const_usize_CodeEntryMapInfo {
        __r
    }
}

impl pointer_traits_547c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_JitAllocation) -> *mut pair_const_usize_JitAllocation { __r }
}

impl pointer_traits_pair_const_usize_JitPage_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_JitPage_ptr) -> *mut pair_const_usize_JitPage_ptr { __r }
}

impl pointer_traits_7765 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_WasmCodePointer) -> *mut pair_const_usize_WasmCodePointer {
        __r
    }
}

impl pointer_traits_c651 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_Float64Constant_ptr,
    ) -> *mut pair_const_usize_Float64Constant_ptr {
        __r
    }
}

impl pointer_traits_ae64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_HeapConstant_ptr) -> *mut pair_const_usize_HeapConstant_ptr {
        __r
    }
}

impl pointer_traits_aa3e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_70c8) -> *mut pair_const_usize_70c8 { __r }
}

impl pointer_traits_pair_const_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_void_ptr) -> *mut pair_const_usize_void_ptr { __r }
}

impl pointer_traits_65be {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_JSDispatchHandle_u32) -> *mut pair_const_JSDispatchHandle_u32 { __r }
}

impl pointer_traits_3f21 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ThreadId_3104) -> *mut pair_const_ThreadId_3104 { __r }
}

impl pointer_traits_3986 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Vector_const_u32_Tree_ptr,
    ) -> *mut pair_const_Vector_const_u32_Tree_ptr {
        __r
    }
}

impl pointer_traits_7dc9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_252d) -> *mut pair_252d { __r }
}

impl pointer_traits_d94a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_AstRawString_ptr_Entry_ptr,
    ) -> *mut pair_const_AstRawString_ptr_Entry_ptr {
        __r
    }
}

impl pointer_traits_53da {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_c3f5) -> *mut pair_const_Builtin_c3f5 { __r }
}

impl pointer_traits_fa3b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Builtin_CallProbabilities,
    ) -> *mut pair_const_Builtin_CallProbabilities {
        __r
    }
}

impl pointer_traits_pair_const_Builtin_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_u32) -> *mut pair_const_Builtin_u32 { __r }
}

impl pointer_traits_39fa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Builtin_Cluster_ptr) -> *mut pair_const_Builtin_Cluster_ptr { __r }
}

impl pointer_traits_9e1c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f37d) -> *mut pair_f37d { __r }
}

impl pointer_traits_dcc6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Handle_HeapObject_usize) -> *mut pair_const_Handle_HeapObject_usize {
        __r
    }
}

impl pointer_traits_bae2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0776) -> *mut pair_0776 { __r }
}

impl pointer_traits_f002 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1640) -> *mut pair_1640 { __r }
}

impl pointer_traits_923f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_b3e6) -> *mut pair_b3e6 { __r }
}

impl pointer_traits_0143 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_RootIndex_RootConstant_ptr,
    ) -> *mut pair_const_RootIndex_RootConstant_ptr {
        __r
    }
}

impl pointer_traits_2f18 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_82de) -> *mut pair_82de { __r }
}

impl pointer_traits_792a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0cf4) -> *mut pair_0cf4 { __r }
}

impl pointer_traits_a3e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_e8fa) -> *mut pair_e8fa { __r }
}

impl pointer_traits_f71e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1c35) -> *mut pair_1c35 { __r }
}

impl pointer_traits_21ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Tagged_Map_7408) -> *mut pair_const_Tagged_Map_7408 { __r }
}

impl pointer_traits_pair_const_Tagged_Smi_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Tagged_Smi_u32) -> *mut pair_const_Tagged_Smi_u32 { __r }
}

impl pointer_traits_pair_const_MoveKey_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_MoveKey_usize) -> *mut pair_const_MoveKey_usize { __r }
}

impl pointer_traits_b36a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3580) -> *mut pair_3580 { __r }
}

impl pointer_traits_de2c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_2ce0) -> *mut pair_2ce0 { __r }
}

impl pointer_traits_33bd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_InstructionOperand_i32) -> *mut pair_const_InstructionOperand_i32 {
        __r
    }
}

impl pointer_traits_d5ab {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_1e97) -> *mut pair_1e97 { __r }
}

impl pointer_traits_081e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_MapRef_ZoneVector_MapRef,
    ) -> *mut pair_const_MapRef_ZoneVector_MapRef {
        __r
    }
}

impl pointer_traits_43ae {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_454e) -> *mut pair_454e { __r }
}

impl pointer_traits_9946 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_2ac4) -> *mut pair_const_RpoNumber_2ac4 { __r }
}

impl pointer_traits_2527 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_2a84) -> *mut pair_const_RpoNumber_2a84 { __r }
}

impl pointer_traits_2110 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RpoNumber_a982) -> *mut pair_const_RpoNumber_a982 { __r }
}

impl pointer_traits_f713 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_LoadOp_ptr_b329) -> *mut pair_const_LoadOp_ptr_b329 { __r }
}

impl pointer_traits_pair_const_OpIndex_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_usize) -> *mut pair_const_OpIndex_usize { __r }
}

impl pointer_traits_fca2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_de11) -> *mut pair_const_OpIndex_de11 { __r }
}

impl pointer_traits_7c1a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_99ac) -> *mut pair_const_OpIndex_99ac { __r }
}

impl pointer_traits_92e2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_dd4e) -> *mut pair_const_OpIndex_dd4e { __r }
}

impl pointer_traits_pair_const_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_OpIndex) -> *mut pair_const_OpIndex_OpIndex { __r }
}

impl pointer_traits_3a96 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_PackNode_ptr) -> *mut pair_const_OpIndex_PackNode_ptr { __r }
}

impl pointer_traits_pair_const_OpIndex_BaseData_ptr {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_OpIndex_BaseData_6c8c3,
    ) -> *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 {
        __r
    }
}

impl pointer_traits_pair_const_OpIndex_ValueType_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_OpIndex_ValueType) -> *mut pair_const_OpIndex_ValueType { __r }
}

impl pointer_traits_02be {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7640) -> *mut pair_7640 { __r }
}

impl pointer_traits_8898 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_df50) -> *mut pair_df50 { __r }
}

impl pointer_traits_a106 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3fd4) -> *mut pair_3fd4 { __r }
}

impl pointer_traits_513a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f3ab) -> *mut pair_f3ab { __r }
}

impl pointer_traits_1bb8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_399f) -> *mut pair_399f { __r }
}

impl pointer_traits_f85e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_BasicBlock_ptr_Block_ptr,
    ) -> *mut pair_const_BasicBlock_ptr_Block_ptr {
        __r
    }
}

impl pointer_traits_3951 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_DeoptFrame_ptr_i32) -> *mut pair_const_DeoptFrame_ptr_i32 { __r }
}

impl pointer_traits_8f97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6cf0) -> *mut pair_6cf0 { __r }
}

impl pointer_traits_00ca {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_NodeBase_ptr_OpIndex) -> *mut pair_const_NodeBase_ptr_OpIndex { __r }
}

impl pointer_traits_9604 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_VirtualObject_ptr_i32) -> *mut pair_const_VirtualObject_ptr_i32 {
        __r
    }
}

impl pointer_traits_b632 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Bytecode_0f59) -> *mut pair_const_Bytecode_0f59 { __r }
}

impl pointer_traits_5413 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_9265) -> *mut pair_9265 { __r }
}

impl pointer_traits_e26d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Key_5a77) -> *mut pair_const_Key_5a77 { __r }
}

impl pointer_traits_a6f7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_90cb) -> *mut pair_90cb { __r }
}

impl pointer_traits_62cd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c9b4) -> *mut pair_c9b4 { __r }
}

impl pointer_traits_cbdf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3afd) -> *mut pair_3afd { __r }
}

impl pointer_traits_6d06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_041c) -> *mut pair_const_String16_041c { __r }
}

impl pointer_traits_b754 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_50e4) -> *mut pair_const_String16_50e4 { __r }
}

impl pointer_traits_3cc4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_094e) -> *mut pair_const_String16_094e { __r }
}

impl pointer_traits_422f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_String16_unique_ptr_Value,
    ) -> *mut pair_const_String16_unique_ptr_Value {
        __r
    }
}

impl pointer_traits_f8ca {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_String16_unordered_set_i32,
    ) -> *mut pair_const_String16_unordered_set_i32 {
        __r
    }
}

impl pointer_traits_b77b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_vector_i32) -> *mut pair_const_String16_vector_i32 { __r }
}

impl pointer_traits_fffc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_011b) -> *mut pair_const_String16_011b { __r }
}

impl pointer_traits_2ef7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_BreakpointInfo) -> *mut pair_const_String16_BreakpointInfo {
        __r
    }
}

impl pointer_traits_dd51 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_String16_7018) -> *mut pair_const_String16_7018 { __r }
}

impl pointer_traits_8bfa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_d8d8) -> *mut pair_d8d8 { __r }
}

impl pointer_traits_0160 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_ptr_u8_ptr) -> *mut pair_const_void_ptr_ptr_u8_ptr { __r }
}

impl pointer_traits_d782 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_void_ptr_ptr) -> *mut pair_const_void_ptr_void_ptr_ptr {
        __r
    }
}

impl __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_void_ptr_usize_ee42e,
    ) -> *mut __Cr_pair_const_void_ptr_usize_ee42e {
        __r
    }
}

impl pointer_traits_a4c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0809) -> *mut pair_0809 { __r }
}

impl pointer_traits_0531 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_cce8) -> *mut pair_cce8 { __r }
}

impl pointer_traits_66c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6c8f) -> *mut pair_6c8f { __r }
}

impl pointer_traits_b336 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c629) -> *mut pair_c629 { __r }
}

impl pointer_traits_3eda {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_58c7) -> *mut pair_58c7 { __r }
}

impl pointer_traits_9042 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Isolate_ptr_HeadAndTail) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        __r
    }
}

impl pointer_traits_34e1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_8a5b) -> *mut pair_8a5b { __r }
}

impl pointer_traits_a7b0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_24f3) -> *mut pair_24f3 { __r }
}

impl pointer_traits_7fdc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Label_ptr_vector_i32) -> *mut pair_const_Label_ptr_vector_i32 { __r }
}

impl pointer_traits_527a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_3980) -> *mut pair_3980 { __r }
}

impl pointer_traits_a2d5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_MutablePage_ptr_isize) -> *mut pair_const_MutablePage_ptr_isize {
        __r
    }
}

impl pointer_traits_2f56 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_71a7) -> *mut pair_71a7 { __r }
}

impl pointer_traits_pair_const_Scope_ptr_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Scope_ptr_i32) -> *mut pair_const_Scope_ptr_i32 { __r }
}

impl pointer_traits_pair_const_Zone_ptr_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Zone_ptr_usize) -> *mut pair_const_Zone_ptr_usize { __r }
}

impl pointer_traits_cd20 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6e40) -> *mut pair_6e40 { __r }
}

impl pointer_traits_603b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_BasicBlock_ptr_Node_ptr) -> *mut pair_const_BasicBlock_ptr_Node_ptr {
        __r
    }
}

impl pointer_traits_6981 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_Impl_ptr_vector_Node_ptr,
    ) -> *mut pair_const_Impl_ptr_vector_Node_ptr {
        __r
    }
}

impl pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Impl_ptr_Node_ptr) -> *mut pair_const_Impl_ptr_Node_ptr { __r }
}

impl pointer_traits_a52d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4d17) -> *mut pair_4d17 { __r }
}

impl pointer_traits_pair_const_Node_ptr_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_bool) -> *mut pair_const_Node_ptr_bool { __r }
}

impl pointer_traits_pair_const_Node_ptr_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_i32) -> *mut pair_const_Node_ptr_i32 { __r }
}

impl pointer_traits_082d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_89b7) -> *mut pair_const_Node_ptr_89b7 { __r }
}

impl pointer_traits_da9d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Node_ptr_e8ba) -> *mut pair_const_Node_ptr_e8ba { __r }
}

impl pointer_traits_a62d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> *mut __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __r
    }
}

impl pointer_traits_77be {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_TopLevelLiveRange_ptr_Vote,
    ) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        __r
    }
}

impl pointer_traits_831a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_TopLevelLiveRange_ptr_i32,
    ) -> *mut pair_const_TopLevelLiveRange_ptr_i32 {
        __r
    }
}

impl pointer_traits_2422 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7cc8) -> *mut pair_7cc8 { __r }
}

impl pointer_traits_213d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_71cf) -> *mut pair_71cf { __r }
}

impl pointer_traits_b268 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_70af) -> *mut pair_70af { __r }
}

impl pointer_traits_a913 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_303e) -> *mut pair_303e { __r }
}

impl pointer_traits_fc00 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ValueNode_ptr_NodeUse) -> *mut pair_const_ValueNode_ptr_NodeUse {
        __r
    }
}

impl pointer_traits_e307 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ValueNode_ptr_Range) -> *mut pair_const_ValueNode_ptr_Range { __r }
}

impl pointer_traits_a319 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_5713) -> *mut pair_5713 { __r }
}

impl pointer_traits_4185 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6a94) -> *mut pair_6a94 { __r }
}

impl pointer_traits_616d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_01e1) -> *mut pair_01e1 { __r }
}

impl pointer_traits_795a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_7c56) -> *mut pair_7c56 { __r }
}

impl pointer_traits_ee9a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_c823) -> *mut pair_c823 { __r }
}

impl pointer_traits_4034 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4b1c) -> *mut pair_4b1c { __r }
}

impl pointer_traits_3abd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_8f31) -> *mut pair_8f31 { __r }
}

impl pointer_traits_5e7c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_a4c2) -> *mut pair_a4c2 { __r }
}

impl pointer_traits_d6f0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_V8RuntimeAgentImpl_ptr_i32,
    ) -> *mut pair_const_V8RuntimeAgentImpl_ptr_i32 {
        __r
    }
}

impl pointer_traits_be7a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_43a2) -> *mut pair_const_void_ptr_43a2 { __r }
}

impl __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr_pair_const_void_ptr_usize_3db30,
    ) -> *mut __Cr_pair_const_void_ptr_usize_3db30 {
        __r
    }
}

impl pointer_traits_0029 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_HeadAndTail) -> *mut pair_const_void_ptr_HeadAndTail { __r }
}

impl pointer_traits_Bracket_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut ControlEquivalence_Bracket) -> *mut ControlEquivalence_Bracket { __r }
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Entry_ptr_0(
    __p: __Cr___wrap_iter_Entry_ptr_8e023,
) -> *mut FastIterateArray_Entry {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_i8_ptr_0(__p: __wrap_iter_i8_ptr) -> *mut i8 { __p.__Cr_op_arrow_const_d15b7() }

#[inline]
pub unsafe fn __to_address_7c1a(__p: __wrap_iter_const_HeapObjectHeader_ptr_ptr) -> *const *const HeapObjectHeader {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i32_ptr_0(__p: __wrap_iter_const_i32_ptr) -> *const i32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_4be7(__p: __wrap_iter_6549) -> *const pair_span_const_u8_span_const_u8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_string_ptr_0(__p: __wrap_iter_const_string_ptr) -> *const string {
    __p.__Cr_op_arrow_const_19336()
}

#[inline]
pub unsafe fn __to_address_2588(__p: __wrap_iter_const_string_view_ptr) -> *const string_view { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u8_ptr_0(__p: __wrap_iter_const_u8_ptr) -> *const u8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u32_ptr_0(__p: __wrap_iter_const_u32_ptr) -> *const u32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_usize_ptr_0(__p: __wrap_iter_const_usize_ptr) -> *const usize {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_u16_ptr_0(__p: __Cr___wrap_iter_const_u16_ptr_b8fd7) -> *const u16 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_bc04(__p: __wrap_iter_769d) -> *const DiscriminatedUnion_f0d8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_5cfb(__p: __wrap_iter_e13a) -> *mut *const TemplateHashMapEntry_d008 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_34b7(__p: __wrap_iter_const_ContextWorklistPair_ptr) -> *const ContextWorklistPair {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_7c9d(__p: __wrap_iter_const_ExternalPointerTag_ptr) -> *const ExternalPointerTag {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_b009(__p: __wrap_iter_CompilationDependency_ptr_ptr) -> *mut *const CompilationDependency {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_fe8d2(
    __p: __Cr___wrap_iter_const_Kind_ptr_15281,
) -> *const Simd128BinopOp_Kind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_const_Kind_ptr_0___wrap_iter_const_Kind_ptr_ref_170_61957(
    __p: __Cr___wrap_iter_const_Kind_ptr_d300a,
) -> *const Simd128UnaryOp_Kind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_db0e(__p: __wrap_iter_const_WasmMemory_ptr) -> *const WasmMemory { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_SweepingState_ptr_0(__p: __wrap_iter_SweepingState_ptr) -> *mut SweepingState {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_BasePage_ptr_ptr_0(__p: __wrap_iter_BasePage_ptr_ptr) -> *mut *mut BasePage {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_4678(__p: __wrap_iter_const_BasePage_ptr_ptr) -> *const *mut BasePage { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_6ddd(__p: __wrap_iter_eba5) -> *mut BasicPersistent_MicrotaskQueue_1c92 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_bcc0(__p: __wrap_iter_const_Entry_ptr_ptr) -> *const *mut FreeList_Entry { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_HeapBase_ptr_ptr_0(__p: __wrap_iter_HeapBase_ptr_ptr) -> *mut *mut HeapBase {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_70fc(__p: __wrap_iter_MoveListener_ptr_ptr) -> *mut *mut MoveListener { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_1ae3(
    __p: __wrap_iter_AllocationObserver_ptr_ptr,
) -> *mut *mut StatsCollector_AllocationObserver {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_0074(__p: __wrap_iter_9cd7) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_f64_ptr_0(__p: __wrap_iter_f64_ptr) -> *mut f64 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_f32_ptr_0(__p: __wrap_iter_f32_ptr) -> *mut f32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_i32_ptr_0(__p: __wrap_iter_i32_ptr) -> *mut i32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_a4cd(__p: __wrap_iter_14cf) -> *mut pair_const_void_ptr_const_void_ptr { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_e34e(__p: __wrap_iter_0d59) -> *mut pair_span_const_u8_span_const_u8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_d090(__p: __wrap_iter_ed40) -> *mut pair_span_const_u8_f2cd { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_usize_u32_ptr_0(
    __p: __wrap_iter_pair_usize_u32_ptr,
) -> *mut pair_usize_u32 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_2a6a(__p: __wrap_iter_pair_usize_usize_ptr) -> *mut pair_usize_usize { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_0a16(__p: __wrap_iter_pair_usize_NormalPage_ptr_ptr) -> *mut pair_usize_NormalPage_ptr {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_fca1(__p: __wrap_iter_2cb0) -> *mut pair_String16_5977 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_6c2f(__p: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_cdd5(__p: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_43e8(
    __p: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_string_ptr_0(__p: __wrap_iter_string_ptr) -> *mut string {
    __p.__Cr_op_arrow_const_88e19()
}

#[inline]
pub unsafe fn __to_address_0186(__p: __wrap_iter_2ed5) -> *mut unique_ptr_array_PersistentNode_256 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_33bb(__p: __wrap_iter_unique_ptr_CpuProfile_ptr) -> *mut unique_ptr_CpuProfile {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_1337(__p: __wrap_iter_unique_ptr_HeapSnapshot_ptr) -> *mut unique_ptr_HeapSnapshot {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_51cf(__p: __wrap_iter_a013) -> *mut unique_ptr_CompilationEventCallback { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_e772(__p: __wrap_iter_unique_ptr_WasmCode_ptr) -> *mut unique_ptr_WasmCode { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_5253(__p: __wrap_iter_545b) -> *mut variant_HistogramUpdate_4b84 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_u8_ptr_0(__p: __wrap_iter_u8_ptr) -> *mut u8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_u32_ptr_0(__p: __wrap_iter_u32_ptr) -> *mut u32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_usize_ptr_0(__p: __wrap_iter_usize_ptr) -> *mut usize { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_MemoryRange_ptr_0(__p: __wrap_iter_MemoryRange_ptr) -> *mut MemoryRange {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_AddressRegion_ptr_0(__p: __wrap_iter_AddressRegion_ptr) -> *mut AddressRegion {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_5361(__p: __wrap_iter_SharedFunctionInfoAndCount_ptr) -> *mut SharedFunctionInfoAndCount {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_a628(
    __p: __wrap_iter_AllocationObserverCounter_ptr,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_BreakLocation_ptr_0(
    __p: __Cr___wrap_iter_BreakLocation_ptr_0e1bb,
) -> *mut BreakLocation {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_871a(__p: __wrap_iter_BuiltinDensitySlot_ptr) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Cluster_ptr_ptr_0(__p: __wrap_iter_Cluster_ptr_ptr) -> *mut *mut Cluster {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_CoverageBlock_ptr_0(__p: __wrap_iter_CoverageBlock_ptr) -> *mut CoverageBlock {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_47c2e(
    __p: __Cr___wrap_iter_CallbackData_ptr_855c7,
) -> *mut GCCallbacks_CallbackData {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_3b8a7(
    __p: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_5bdd(__p: __wrap_iter_dceb) -> *mut *mut HeapObjectAllocationTracker { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Isolate_ptr_ptr_0(__p: __wrap_iter_Isolate_ptr_ptr) -> *mut *mut Isolate {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_LargePage_ptr_ptr_0(__p: __wrap_iter_LargePage_ptr_ptr) -> *mut *mut LargePage {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Job_ptr_ptr_0(
    __p: __wrap_iter_Job_ptr_ptr,
) -> *mut *mut LazyCompileDispatcher_Job {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_c26c(__p: __wrap_iter_LogEventListener_ptr_ptr) -> *mut *mut LogEventListener {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_6a1a(__p: __wrap_iter_PooledVirtualMemory_ptr) -> *mut MemoryPool_PooledVirtualMemory {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_f530(__p: __wrap_iter_MutablePage_ptr_ptr) -> *mut *mut MutablePage { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_NormalPage_ptr_ptr_0(
    __p: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
) -> *mut *mut NormalPage {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_d8f7(__p: __wrap_iter_NumberFormatSpan_ptr) -> *mut NumberFormatSpan { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_ObjectData_ptr_0(
    __p: __wrap_iter_ObjectData_ptr,
) -> *mut ObjectStats_ObjectData {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_PooledPage_ptr_0(__p: __wrap_iter_PooledPage_ptr) -> *mut PooledPage {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_cfb2(__p: __wrap_iter_Tagged_HeapObject_ptr) -> *mut Tagged_HeapObject { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Variable_ptr_ptr_0(__p: __wrap_iter_Variable_ptr_ptr) -> *mut *mut Variable {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Zone_ptr_ptr_0(__p: __wrap_iter_Zone_ptr_ptr) -> *mut *mut Zone {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_CaseInfo_ptr_0(__p: __wrap_iter_CaseInfo_ptr) -> *mut CaseInfo { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_587b(__p: __wrap_iter_const_ValueNode_ptr_ptr) -> *const *mut ValueNode { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_3895(__p: __wrap_iter_WeakScriptHandle_ptr) -> *mut WeakScriptHandle { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmCode_ptr_ptr_0(__p: __wrap_iter_WasmCode_ptr_ptr) -> *mut *mut WasmCode {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_ea75(__p: __wrap_iter_WasmCompilationUnit_ptr) -> *mut WasmCompilationUnit { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmExport_ptr_0(__p: __wrap_iter_WasmExport_ptr) -> *mut WasmExport {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Sampler_ptr_ptr_0(__p: __wrap_iter_Sampler_ptr_ptr) -> *mut *mut Sampler {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_String16_ptr_0(__p: __wrap_iter_String16_ptr) -> *mut String16 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_9792(
    __p: __wrap_iter_HeapSnapshotTask_ptr_ptr,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_fn_ptr_0(
    __p: __wrap_iter_fn_ptr,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __p.op_arrow()
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_e3f8(
    __p: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
) -> *mut __forward_begin_node_2fe8 {
    if !__p.is_null() {
        pointer_traits_b7b7::pointer_to(__p as *mut __forward_begin_node_2fe8)
    } else {
        std::ptr::null_mut::<__forward_begin_node_2fe8>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6de2(__p: *mut __forward_list_node_399f) -> *mut __forward_begin_node_9703 {
    if !__p.is_null() {
        pointer_traits_c478::pointer_to(__p as *mut __forward_begin_node_9703)
    } else {
        std::ptr::null_mut::<__forward_begin_node_9703>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d957(__p: *mut __forward_list_node_564b) -> *mut __forward_begin_node_a489 {
    if !__p.is_null() {
        pointer_traits_8956::pointer_to(__p as *mut __forward_begin_node_a489)
    } else {
        std::ptr::null_mut::<__forward_begin_node_a489>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6beb(
    __p: *mut __forward_list_node_HeapNumberRequest_void_ptr,
) -> *mut __forward_begin_node_d2f0 {
    if !__p.is_null() {
        pointer_traits_406f::pointer_to(__p as *mut __forward_begin_node_d2f0)
    } else {
        std::ptr::null_mut::<__forward_begin_node_d2f0>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b602(
    __p: *mut __forward_list_node_MessageDetails_void_ptr,
) -> *mut __forward_begin_node_ffaf {
    if !__p.is_null() {
        pointer_traits_3c31::pointer_to(__p as *mut __forward_begin_node_ffaf)
    } else {
        std::ptr::null_mut::<__forward_begin_node_ffaf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f788(
    __p: *mut __forward_begin_node_2fe8,
) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_c6d8::pointer_to(__p as *mut __forward_list_node_const_AstRawString_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_const_AstRawString_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4164(__p: *mut __forward_begin_node_9703) -> *mut __forward_list_node_399f {
    if !__p.is_null() {
        pointer_traits_a2b9::pointer_to(__p as *mut __forward_list_node_399f)
    } else {
        std::ptr::null_mut::<__forward_list_node_399f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ec7(__p: *mut __forward_begin_node_a489) -> *mut __forward_list_node_564b {
    if !__p.is_null() {
        pointer_traits_b2e9::pointer_to(__p as *mut __forward_list_node_564b)
    } else {
        std::ptr::null_mut::<__forward_list_node_564b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9d2(
    __p: *mut __forward_begin_node_d2f0,
) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
    if !__p.is_null() {
        pointer_traits_6ee9::pointer_to(__p as *mut __forward_list_node_HeapNumberRequest_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_HeapNumberRequest_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d6d(
    __p: *mut __forward_begin_node_ffaf,
) -> *mut __forward_list_node_MessageDetails_void_ptr {
    if !__p.is_null() {
        pointer_traits_a985::pointer_to(__p as *mut __forward_list_node_MessageDetails_void_ptr)
    } else {
        std::ptr::null_mut::<__forward_list_node_MessageDetails_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74d2(
    __p: *mut __tree_node_u16_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2c47(
    __p: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_001e(
    __p: *mut __tree_node_3144,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a8c(
    __p: *mut __tree_node_const_Block_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c587(
    __p: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e521(
    __p: *mut __tree_node_WeakCallbackItem_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_93c2(
    __p: *mut __tree_node_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c5c(
    __p: *mut __tree_node_1f21,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_761f(
    __p: *mut __tree_node_8e2d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c2d8(
    __p: *mut __tree_node_b1f7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9791(
    __p: *mut __tree_node_c9a1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ee2(
    __p: *mut __tree_node_b6f5,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed88(
    __p: *mut __tree_node_a337,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bec9(
    __p: *mut __tree_node_a66a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2770(
    __p: *mut __tree_node_d3eb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9b8(
    __p: *mut __tree_node___value_type_f64_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8f83(
    __p: *mut __tree_node_53ab,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_38bb(
    __p: *mut __tree_node_cc8f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f246(
    __p: *mut __tree_node___value_type_i32_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d30(
    __p: *mut __tree_node_84b9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dfdd(
    __p: *mut __tree_node_11e7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cd3e(
    __p: *mut __tree_node_6134,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddcf(
    __p: *mut __tree_node_f713,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c3c(
    __p: *mut __tree_node_59ea,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6370(
    __p: *mut __tree_node_ebeb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4a8b(
    __p: *mut __tree_node_b798,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed31(
    __p: *mut __tree_node_3004,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1604(
    __p: *mut __tree_node_d1ff,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d40(
    __p: *mut __tree_node_48d6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e645(
    __p: *mut __tree_node_732c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe49(
    __p: *mut __tree_node_5666,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d04(
    __p: *mut __tree_node_24fd,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3481(
    __p: *mut __tree_node_8be6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c11e(
    __p: *mut __tree_node_1ad7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ce7(
    __p: *mut __tree_node_9c0f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fc6(
    __p: *mut __tree_node_05fb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4777(
    __p: *mut __tree_node_4ae9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5b72(
    __p: *mut __tree_node_b17c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_03a5(
    __p: *mut __tree_node_7b5e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c035(
    __p: *mut __tree_node_8aee,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0f53(
    __p: *mut __tree_node_0dde,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_089e(
    __p: *mut __tree_node_3008,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_303a(
    __p: *mut __tree_node_5333,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d53b(
    __p: *mut __tree_node_6ae1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e685(
    __p: *mut __tree_node_a56f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d57(
    __p: *mut __tree_node_b63b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3c9d(
    __p: *mut __tree_node_7f6d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4955(
    __p: *mut __tree_node_dafc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9b0b(
    __p: *mut __tree_node_efc7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6309(
    __p: *mut __tree_node_8f77,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8586(
    __p: *mut __tree_node_2ade,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_697a(
    __p: *mut __tree_node_8b9f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a155(
    __p: *mut __tree_node_a0cb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aec9(
    __p: *mut __tree_node_73e4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_57dd(
    __p: *mut __tree_node___value_type_u8_u8_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ab9e(
    __p: *mut __tree_node___value_type_u32_bool_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5da7(
    __p: *mut __tree_node___value_type_u32_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_df8f(
    __p: *mut __tree_node___value_type_u32_string_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_28a4(
    __p: *mut __tree_node_0184,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9787(
    __p: *mut __tree_node_9f1a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d9e(
    __p: *mut __tree_node_0f1e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b8d(
    __p: *mut __tree_node___value_type_u32_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2f68(
    __p: *mut __tree_node_ae1d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_518d(
    __p: *mut __tree_node_3baf,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4ea(
    __p: *mut __tree_node_6d9e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96df(
    __p: *mut __tree_node_36ca,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_409e(
    __p: *mut __tree_node_97ae,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a45d(
    __p: *mut __tree_node_6a12,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a23(
    __p: *mut __tree_node_fa79,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0f96(
    __p: *mut __tree_node_e1ab,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ecb4(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_557c(
    __p: *mut __tree_node_9cf2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0368(
    __p: *mut __tree_node_43a7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_124f(
    __p: *mut __tree_node_f73a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee77(
    __p: *mut __tree_node___value_type_usize_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b0a(
    __p: *mut __tree_node_5714,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9e1(
    __p: *mut __tree_node_66eb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a865(
    __p: *mut __tree_node_b2bc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a139(
    __p: *mut __tree_node_8e5b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0195(
    __p: *mut __tree_node_93b1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_09c1(
    __p: *mut __tree_node_c255,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_669e(
    __p: *mut __tree_node_bafa,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eb5a(
    __p: *mut __tree_node_117c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8e2c(
    __p: *mut __tree_node_6270,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4d73(
    __p: *mut __tree_node_77c2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b81b(
    __p: *mut __tree_node_81d7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d4f(
    __p: *mut __tree_node_adf4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64b9(
    __p: *mut __tree_node_5033,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c6a6(
    __p: *mut __tree_node_eb0c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bbeb(
    __p: *mut __tree_node_651f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_815b(
    __p: *mut __tree_node_44d3,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1532(
    __p: *mut __tree_node_954c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e51b(
    __p: *mut __tree_node_73f1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_af92(
    __p: *mut __tree_node_3bdf,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_47f1(
    __p: *mut __tree_node_ba8e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_093c(
    __p: *mut __tree_node_5e68,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_07bf(
    __p: *mut __tree_node_a021,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_30e5(
    __p: *mut __tree_node_3428,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5dd1(
    __p: *mut __tree_node_bd7b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_27b9(
    __p: *mut __tree_node_47e4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c37c(
    __p: *mut __tree_node_2807,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_961c(
    __p: *mut __tree_node_d1cc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf24(
    __p: *mut __tree_node_2cbb,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7089(
    __p: *mut __tree_node_084e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7ae6(
    __p: *mut __tree_node_384f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8855(
    __p: *mut __tree_node_967c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_211f(
    __p: *mut __tree_node_685b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa7d(
    __p: *mut __tree_node_00c2,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b48c(
    __p: *mut __tree_node_f711,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6f22(
    __p: *mut __tree_node_e44b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2180(
    __p: *mut __tree_node_47d6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a0b(
    __p: *mut __tree_node_d317,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6849(
    __p: *mut __tree_node_d506,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e9d5(
    __p: *mut __tree_node_8291,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf97(
    __p: *mut __tree_node_b09d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_79c7(
    __p: *mut __tree_node_bb96,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_abb0(
    __p: *mut __tree_node_8293,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b41e(
    __p: *mut __tree_node_1af7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6e65(
    __p: *mut __tree_node_817c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_48cb(
    __p: *mut __tree_node_97bc,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8318(
    __p: *mut __tree_node_bc6c,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8fce(
    __p: *mut __tree_node_4a0d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b592(
    __p: *mut __tree_node_daaa,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5fb3(
    __p: *mut __tree_node_d314,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb5f(
    __p: *mut __tree_node_a2d9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6229(
    __p: *mut __tree_node_9127,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee44(
    __p: *mut __tree_node_e851,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c70(
    __p: *mut __tree_node_b6a4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8cb(
    __p: *mut __tree_node_2b94,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2574(
    __p: *mut __tree_node_3e1f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1f6c(
    __p: *mut __tree_node_020e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad61(
    __p: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c49(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6306(
    __p: *mut __tree_node_string_view_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_be09(
    __p: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_519b(
    __p: *mut __tree_node_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d61(
    __p: *mut __tree_node_usize_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_597a(
    __p: *mut __tree_node_AddressRegion_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4444(
    __p: *mut __tree_node_Builtin_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_644b(
    __p: *mut __tree_node_ElementsKind_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3746(
    __p: *mut __tree_node_Handle_SourceTextModule_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b7de(
    __p: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cf2c(
    __p: *mut __Cr___tree_node_Segment_void_ptr_b157e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_21ad(
    __p: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4bd9(
    __p: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d013(
    __p: *mut __tree_node_Tagged_AccessorPair_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5e5a(
    __p: *mut __tree_node_Variable_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9e5(
    __p: *mut __tree_node_Impl_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3cfd(
    __p: *mut __tree_node_InstructionOperand_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e19f(
    __p: *mut __tree_node_Candidate_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c918(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0550(
    __p: *mut __tree_node_Node_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c502(
    __p: *mut __tree_node_RpoNumber_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4428(
    __p: *mut __tree_node_OpIndex_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0ffe(
    __p: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2153(
    __p: *mut __tree_node_BasicBlock_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9a66(
    __p: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1e9(
    __p: *mut __tree_node_PropertyKey_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_66c5(
    __p: *mut __tree_node_ValueNode_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe13(
    __p: *mut __tree_node_String16_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_69e8(
    __p: *mut __tree_node_void_ptr_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4694(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ff57(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_586c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d724::pointer_to(__p as *mut __tree_node_const_MemoryChunk_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_MemoryChunk_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ed4(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_MemoryChunk_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d724::pointer_to(__p as *mut __tree_node_const_MemoryChunk_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_MemoryChunk_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4e3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3144 {
    if !__p.is_null() {
        pointer_traits_62cf::pointer_to(__p as *mut __tree_node_3144)
    } else {
        std::ptr::null_mut::<__tree_node_3144>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d4d4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3144 {
    if !__p.is_null() {
        pointer_traits_62cf::pointer_to(__p as *mut __tree_node_3144)
    } else {
        std::ptr::null_mut::<__tree_node_3144>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1935(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_Block_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_0941::pointer_to(__p as *mut __tree_node_const_Block_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Block_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_94e6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_Block_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_0941::pointer_to(__p as *mut __tree_node_const_Block_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_Block_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7fd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8395::pointer_to(__p as *mut __tree_node_HeapObjectHeader_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_HeapObjectHeader_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3c5f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_HeapObjectHeader_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8395::pointer_to(__p as *mut __tree_node_HeapObjectHeader_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_HeapObjectHeader_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ef7f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_WeakCallbackItem_void_ptr {
    if !__p.is_null() {
        pointer_traits_9a39::pointer_to(__p as *mut __tree_node_WeakCallbackItem_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_WeakCallbackItem_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_46d6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_WeakCallbackItem_void_ptr {
    if !__p.is_null() {
        pointer_traits_9a39::pointer_to(__p as *mut __tree_node_WeakCallbackItem_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_WeakCallbackItem_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d8f7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f4e0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b3f6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1f21 {
    if !__p.is_null() {
        pointer_traits_6a5b::pointer_to(__p as *mut __tree_node_1f21)
    } else {
        std::ptr::null_mut::<__tree_node_1f21>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_922b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1f21 {
    if !__p.is_null() {
        pointer_traits_6a5b::pointer_to(__p as *mut __tree_node_1f21)
    } else {
        std::ptr::null_mut::<__tree_node_1f21>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_340f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8e2d {
    if !__p.is_null() {
        pointer_traits_106e::pointer_to(__p as *mut __tree_node_8e2d)
    } else {
        std::ptr::null_mut::<__tree_node_8e2d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_02fd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8e2d {
    if !__p.is_null() {
        pointer_traits_106e::pointer_to(__p as *mut __tree_node_8e2d)
    } else {
        std::ptr::null_mut::<__tree_node_8e2d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c223(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b1f7 {
    if !__p.is_null() {
        pointer_traits_d919::pointer_to(__p as *mut __tree_node_b1f7)
    } else {
        std::ptr::null_mut::<__tree_node_b1f7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1524(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b1f7 {
    if !__p.is_null() {
        pointer_traits_d919::pointer_to(__p as *mut __tree_node_b1f7)
    } else {
        std::ptr::null_mut::<__tree_node_b1f7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3671(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c9a1 {
    if !__p.is_null() {
        pointer_traits_722d::pointer_to(__p as *mut __tree_node_c9a1)
    } else {
        std::ptr::null_mut::<__tree_node_c9a1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a9a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c9a1 {
    if !__p.is_null() {
        pointer_traits_722d::pointer_to(__p as *mut __tree_node_c9a1)
    } else {
        std::ptr::null_mut::<__tree_node_c9a1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a20(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b6f5 {
    if !__p.is_null() {
        pointer_traits_49f1::pointer_to(__p as *mut __tree_node_b6f5)
    } else {
        std::ptr::null_mut::<__tree_node_b6f5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c791(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b6f5 {
    if !__p.is_null() {
        pointer_traits_49f1::pointer_to(__p as *mut __tree_node_b6f5)
    } else {
        std::ptr::null_mut::<__tree_node_b6f5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd3b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a337 {
    if !__p.is_null() {
        pointer_traits_8e42::pointer_to(__p as *mut __tree_node_a337)
    } else {
        std::ptr::null_mut::<__tree_node_a337>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f9c(__p: *mut __tree_node_a337) -> *mut __tree_node_a337 {
    if !__p.is_null() { pointer_traits_8e42::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_a337>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7c04(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a337 {
    if !__p.is_null() {
        pointer_traits_8e42::pointer_to(__p as *mut __tree_node_a337)
    } else {
        std::ptr::null_mut::<__tree_node_a337>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_13a8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a66a {
    if !__p.is_null() {
        pointer_traits_cdf1::pointer_to(__p as *mut __tree_node_a66a)
    } else {
        std::ptr::null_mut::<__tree_node_a66a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6311(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a66a {
    if !__p.is_null() {
        pointer_traits_cdf1::pointer_to(__p as *mut __tree_node_a66a)
    } else {
        std::ptr::null_mut::<__tree_node_a66a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4deb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p as *mut __tree_node_d3eb)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_53f8(__p: *mut __tree_node_d3eb) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d80(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d3eb {
    if !__p.is_null() {
        __Cr_pointer_traits_89f2_f89f2::pointer_to(__p as *mut __tree_node_d3eb)
    } else {
        std::ptr::null_mut::<__tree_node_d3eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a2b3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_f64_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed28::pointer_to(__p as *mut __tree_node___value_type_f64_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_f64_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_31ca(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_f64_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed28::pointer_to(__p as *mut __tree_node___value_type_f64_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_f64_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a933(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_53ab {
    if !__p.is_null() {
        pointer_traits_74fc::pointer_to(__p as *mut __tree_node_53ab)
    } else {
        std::ptr::null_mut::<__tree_node_53ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_86f7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_53ab {
    if !__p.is_null() {
        pointer_traits_74fc::pointer_to(__p as *mut __tree_node_53ab)
    } else {
        std::ptr::null_mut::<__tree_node_53ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9425(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_cc8f {
    if !__p.is_null() {
        pointer_traits_f440::pointer_to(__p as *mut __tree_node_cc8f)
    } else {
        std::ptr::null_mut::<__tree_node_cc8f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d44a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_cc8f {
    if !__p.is_null() {
        pointer_traits_f440::pointer_to(__p as *mut __tree_node_cc8f)
    } else {
        std::ptr::null_mut::<__tree_node_cc8f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0553(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_18b7::pointer_to(__p as *mut __tree_node___value_type_i32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_26c9(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_18b7::pointer_to(__p as *mut __tree_node___value_type_i32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ccde(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_84b9 {
    if !__p.is_null() {
        pointer_traits_0a5d::pointer_to(__p as *mut __tree_node_84b9)
    } else {
        std::ptr::null_mut::<__tree_node_84b9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdc3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_84b9 {
    if !__p.is_null() {
        pointer_traits_0a5d::pointer_to(__p as *mut __tree_node_84b9)
    } else {
        std::ptr::null_mut::<__tree_node_84b9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a1e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_11e7 {
    if !__p.is_null() {
        pointer_traits_5105::pointer_to(__p as *mut __tree_node_11e7)
    } else {
        std::ptr::null_mut::<__tree_node_11e7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7772(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_11e7 {
    if !__p.is_null() {
        pointer_traits_5105::pointer_to(__p as *mut __tree_node_11e7)
    } else {
        std::ptr::null_mut::<__tree_node_11e7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f41(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6134 {
    if !__p.is_null() {
        pointer_traits_9576::pointer_to(__p as *mut __tree_node_6134)
    } else {
        std::ptr::null_mut::<__tree_node_6134>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d1b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6134 {
    if !__p.is_null() {
        pointer_traits_9576::pointer_to(__p as *mut __tree_node_6134)
    } else {
        std::ptr::null_mut::<__tree_node_6134>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_16f2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f713 {
    if !__p.is_null() {
        pointer_traits_4ed9::pointer_to(__p as *mut __tree_node_f713)
    } else {
        std::ptr::null_mut::<__tree_node_f713>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a5ba(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f713 {
    if !__p.is_null() {
        pointer_traits_4ed9::pointer_to(__p as *mut __tree_node_f713)
    } else {
        std::ptr::null_mut::<__tree_node_f713>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_065b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_59ea {
    if !__p.is_null() {
        pointer_traits_560a::pointer_to(__p as *mut __tree_node_59ea)
    } else {
        std::ptr::null_mut::<__tree_node_59ea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fe4b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_59ea {
    if !__p.is_null() {
        pointer_traits_560a::pointer_to(__p as *mut __tree_node_59ea)
    } else {
        std::ptr::null_mut::<__tree_node_59ea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_83d4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ebeb {
    if !__p.is_null() {
        pointer_traits_4515::pointer_to(__p as *mut __tree_node_ebeb)
    } else {
        std::ptr::null_mut::<__tree_node_ebeb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_27b8(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ebeb {
    if !__p.is_null() {
        pointer_traits_4515::pointer_to(__p as *mut __tree_node_ebeb)
    } else {
        std::ptr::null_mut::<__tree_node_ebeb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d64d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b798 {
    if !__p.is_null() {
        pointer_traits_b796::pointer_to(__p as *mut __tree_node_b798)
    } else {
        std::ptr::null_mut::<__tree_node_b798>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1859(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b798 {
    if !__p.is_null() {
        pointer_traits_b796::pointer_to(__p as *mut __tree_node_b798)
    } else {
        std::ptr::null_mut::<__tree_node_b798>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d09b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3004 {
    if !__p.is_null() {
        pointer_traits_b2e8::pointer_to(__p as *mut __tree_node_3004)
    } else {
        std::ptr::null_mut::<__tree_node_3004>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0e12(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3004 {
    if !__p.is_null() {
        pointer_traits_b2e8::pointer_to(__p as *mut __tree_node_3004)
    } else {
        std::ptr::null_mut::<__tree_node_3004>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_431c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d1ff {
    if !__p.is_null() {
        pointer_traits_f1ce::pointer_to(__p as *mut __tree_node_d1ff)
    } else {
        std::ptr::null_mut::<__tree_node_d1ff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cdc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d1ff {
    if !__p.is_null() {
        pointer_traits_f1ce::pointer_to(__p as *mut __tree_node_d1ff)
    } else {
        std::ptr::null_mut::<__tree_node_d1ff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_894a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_48d6 {
    if !__p.is_null() {
        pointer_traits_7148::pointer_to(__p as *mut __tree_node_48d6)
    } else {
        std::ptr::null_mut::<__tree_node_48d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f945(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_48d6 {
    if !__p.is_null() {
        pointer_traits_7148::pointer_to(__p as *mut __tree_node_48d6)
    } else {
        std::ptr::null_mut::<__tree_node_48d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4dce(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_732c {
    if !__p.is_null() {
        pointer_traits_8dfe::pointer_to(__p as *mut __tree_node_732c)
    } else {
        std::ptr::null_mut::<__tree_node_732c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_704d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_732c {
    if !__p.is_null() {
        pointer_traits_8dfe::pointer_to(__p as *mut __tree_node_732c)
    } else {
        std::ptr::null_mut::<__tree_node_732c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6cf5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5666 {
    if !__p.is_null() {
        pointer_traits_a7e0::pointer_to(__p as *mut __tree_node_5666)
    } else {
        std::ptr::null_mut::<__tree_node_5666>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d3fc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5666 {
    if !__p.is_null() {
        pointer_traits_a7e0::pointer_to(__p as *mut __tree_node_5666)
    } else {
        std::ptr::null_mut::<__tree_node_5666>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3656(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_24fd {
    if !__p.is_null() {
        pointer_traits_53ae::pointer_to(__p as *mut __tree_node_24fd)
    } else {
        std::ptr::null_mut::<__tree_node_24fd>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_458f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_24fd {
    if !__p.is_null() {
        pointer_traits_53ae::pointer_to(__p as *mut __tree_node_24fd)
    } else {
        std::ptr::null_mut::<__tree_node_24fd>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdd8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8be6 {
    if !__p.is_null() {
        pointer_traits_c5d0::pointer_to(__p as *mut __tree_node_8be6)
    } else {
        std::ptr::null_mut::<__tree_node_8be6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5c32(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8be6 {
    if !__p.is_null() {
        pointer_traits_c5d0::pointer_to(__p as *mut __tree_node_8be6)
    } else {
        std::ptr::null_mut::<__tree_node_8be6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_90f9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1ad7 {
    if !__p.is_null() {
        pointer_traits_cc67::pointer_to(__p as *mut __tree_node_1ad7)
    } else {
        std::ptr::null_mut::<__tree_node_1ad7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f014(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1ad7 {
    if !__p.is_null() {
        pointer_traits_cc67::pointer_to(__p as *mut __tree_node_1ad7)
    } else {
        std::ptr::null_mut::<__tree_node_1ad7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c18d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9c0f {
    if !__p.is_null() {
        pointer_traits_229d::pointer_to(__p as *mut __tree_node_9c0f)
    } else {
        std::ptr::null_mut::<__tree_node_9c0f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_80ed(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9c0f {
    if !__p.is_null() {
        pointer_traits_229d::pointer_to(__p as *mut __tree_node_9c0f)
    } else {
        std::ptr::null_mut::<__tree_node_9c0f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aed8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_05fb {
    if !__p.is_null() {
        pointer_traits_e0d4::pointer_to(__p as *mut __tree_node_05fb)
    } else {
        std::ptr::null_mut::<__tree_node_05fb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_55d7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_05fb {
    if !__p.is_null() {
        pointer_traits_e0d4::pointer_to(__p as *mut __tree_node_05fb)
    } else {
        std::ptr::null_mut::<__tree_node_05fb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eae5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4ae9 {
    if !__p.is_null() {
        pointer_traits_23ac::pointer_to(__p as *mut __tree_node_4ae9)
    } else {
        std::ptr::null_mut::<__tree_node_4ae9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c082(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4ae9 {
    if !__p.is_null() {
        pointer_traits_23ac::pointer_to(__p as *mut __tree_node_4ae9)
    } else {
        std::ptr::null_mut::<__tree_node_4ae9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a965(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b17c {
    if !__p.is_null() {
        pointer_traits_7f42::pointer_to(__p as *mut __tree_node_b17c)
    } else {
        std::ptr::null_mut::<__tree_node_b17c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f361(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b17c {
    if !__p.is_null() {
        pointer_traits_7f42::pointer_to(__p as *mut __tree_node_b17c)
    } else {
        std::ptr::null_mut::<__tree_node_b17c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ffc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7b5e {
    if !__p.is_null() {
        pointer_traits_e107::pointer_to(__p as *mut __tree_node_7b5e)
    } else {
        std::ptr::null_mut::<__tree_node_7b5e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_770a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7b5e {
    if !__p.is_null() {
        pointer_traits_e107::pointer_to(__p as *mut __tree_node_7b5e)
    } else {
        std::ptr::null_mut::<__tree_node_7b5e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3302(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8aee {
    if !__p.is_null() {
        pointer_traits_9b7d::pointer_to(__p as *mut __tree_node_8aee)
    } else {
        std::ptr::null_mut::<__tree_node_8aee>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddce(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8aee {
    if !__p.is_null() {
        pointer_traits_9b7d::pointer_to(__p as *mut __tree_node_8aee)
    } else {
        std::ptr::null_mut::<__tree_node_8aee>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c120(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0dde {
    if !__p.is_null() {
        pointer_traits_fe5d::pointer_to(__p as *mut __tree_node_0dde)
    } else {
        std::ptr::null_mut::<__tree_node_0dde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a18(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0dde {
    if !__p.is_null() {
        pointer_traits_fe5d::pointer_to(__p as *mut __tree_node_0dde)
    } else {
        std::ptr::null_mut::<__tree_node_0dde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3272(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3008 {
    if !__p.is_null() {
        pointer_traits_b7c1::pointer_to(__p as *mut __tree_node_3008)
    } else {
        std::ptr::null_mut::<__tree_node_3008>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_38b4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3008 {
    if !__p.is_null() {
        pointer_traits_b7c1::pointer_to(__p as *mut __tree_node_3008)
    } else {
        std::ptr::null_mut::<__tree_node_3008>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d0fe(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5333 {
    if !__p.is_null() {
        pointer_traits_2d7d::pointer_to(__p as *mut __tree_node_5333)
    } else {
        std::ptr::null_mut::<__tree_node_5333>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3f66(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5333 {
    if !__p.is_null() {
        pointer_traits_2d7d::pointer_to(__p as *mut __tree_node_5333)
    } else {
        std::ptr::null_mut::<__tree_node_5333>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_570f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6ae1 {
    if !__p.is_null() {
        pointer_traits_b347::pointer_to(__p as *mut __tree_node_6ae1)
    } else {
        std::ptr::null_mut::<__tree_node_6ae1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_235e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6ae1 {
    if !__p.is_null() {
        pointer_traits_b347::pointer_to(__p as *mut __tree_node_6ae1)
    } else {
        std::ptr::null_mut::<__tree_node_6ae1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2e1d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a56f {
    if !__p.is_null() {
        pointer_traits_4f9e::pointer_to(__p as *mut __tree_node_a56f)
    } else {
        std::ptr::null_mut::<__tree_node_a56f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b91(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a56f {
    if !__p.is_null() {
        pointer_traits_4f9e::pointer_to(__p as *mut __tree_node_a56f)
    } else {
        std::ptr::null_mut::<__tree_node_a56f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_04e8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b63b {
    if !__p.is_null() {
        pointer_traits_3a87::pointer_to(__p as *mut __tree_node_b63b)
    } else {
        std::ptr::null_mut::<__tree_node_b63b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a1d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b63b {
    if !__p.is_null() {
        pointer_traits_3a87::pointer_to(__p as *mut __tree_node_b63b)
    } else {
        std::ptr::null_mut::<__tree_node_b63b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_07b7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_114e7(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fde3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_114e7(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb99(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_dafc {
    if !__p.is_null() {
        pointer_traits_635c::pointer_to(__p as *mut __tree_node_dafc)
    } else {
        std::ptr::null_mut::<__tree_node_dafc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb59(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_dafc {
    if !__p.is_null() {
        pointer_traits_635c::pointer_to(__p as *mut __tree_node_dafc)
    } else {
        std::ptr::null_mut::<__tree_node_dafc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce67(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_efc7 {
    if !__p.is_null() {
        pointer_traits_ea60::pointer_to(__p as *mut __tree_node_efc7)
    } else {
        std::ptr::null_mut::<__tree_node_efc7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd26(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_efc7 {
    if !__p.is_null() {
        pointer_traits_ea60::pointer_to(__p as *mut __tree_node_efc7)
    } else {
        std::ptr::null_mut::<__tree_node_efc7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed20(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8f77 {
    if !__p.is_null() {
        pointer_traits_c9c4::pointer_to(__p as *mut __tree_node_8f77)
    } else {
        std::ptr::null_mut::<__tree_node_8f77>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0c29(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8f77 {
    if !__p.is_null() {
        pointer_traits_c9c4::pointer_to(__p as *mut __tree_node_8f77)
    } else {
        std::ptr::null_mut::<__tree_node_8f77>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d5ba(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_404f3(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29b7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_404f3(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aabe(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8b9f {
    if !__p.is_null() {
        pointer_traits_46eb::pointer_to(__p as *mut __tree_node_8b9f)
    } else {
        std::ptr::null_mut::<__tree_node_8b9f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9bad(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8b9f {
    if !__p.is_null() {
        pointer_traits_46eb::pointer_to(__p as *mut __tree_node_8b9f)
    } else {
        std::ptr::null_mut::<__tree_node_8b9f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0cc9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a0cb {
    if !__p.is_null() {
        pointer_traits_8a15::pointer_to(__p as *mut __tree_node_a0cb)
    } else {
        std::ptr::null_mut::<__tree_node_a0cb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e1fe(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a0cb {
    if !__p.is_null() {
        pointer_traits_8a15::pointer_to(__p as *mut __tree_node_a0cb)
    } else {
        std::ptr::null_mut::<__tree_node_a0cb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64a4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_73e4 {
    if !__p.is_null() {
        pointer_traits_940b::pointer_to(__p as *mut __tree_node_73e4)
    } else {
        std::ptr::null_mut::<__tree_node_73e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7670(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_73e4 {
    if !__p.is_null() {
        pointer_traits_940b::pointer_to(__p as *mut __tree_node_73e4)
    } else {
        std::ptr::null_mut::<__tree_node_73e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4c31(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits_914b::pointer_to(__p as *mut __tree_node___value_type_u8_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u8_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d879(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u8_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits_914b::pointer_to(__p as *mut __tree_node___value_type_u8_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u8_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a8a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_9993::pointer_to(__p as *mut __tree_node___value_type_u32_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c519(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_9993::pointer_to(__p as *mut __tree_node___value_type_u32_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_719b(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_fa3e::pointer_to(__p as *mut __tree_node___value_type_u32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b6e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_abca::pointer_to(__p as *mut __tree_node___value_type_u32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_13c8(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_abca::pointer_to(__p as *mut __tree_node___value_type_u32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6a28(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0184 {
    if !__p.is_null() {
        pointer_traits_633e::pointer_to(__p as *mut __tree_node_0184)
    } else {
        std::ptr::null_mut::<__tree_node_0184>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_892b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0184 {
    if !__p.is_null() {
        pointer_traits_633e::pointer_to(__p as *mut __tree_node_0184)
    } else {
        std::ptr::null_mut::<__tree_node_0184>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e477(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9f1a {
    if !__p.is_null() {
        pointer_traits_add3::pointer_to(__p as *mut __tree_node_9f1a)
    } else {
        std::ptr::null_mut::<__tree_node_9f1a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5ab5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9f1a {
    if !__p.is_null() {
        pointer_traits_add3::pointer_to(__p as *mut __tree_node_9f1a)
    } else {
        std::ptr::null_mut::<__tree_node_9f1a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc7b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0f1e {
    if !__p.is_null() {
        pointer_traits_bb33::pointer_to(__p as *mut __tree_node_0f1e)
    } else {
        std::ptr::null_mut::<__tree_node_0f1e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4bd5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0f1e {
    if !__p.is_null() {
        pointer_traits_bb33::pointer_to(__p as *mut __tree_node_0f1e)
    } else {
        std::ptr::null_mut::<__tree_node_0f1e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fd30(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_060b::pointer_to(__p as *mut __tree_node___value_type_u32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c002(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_060b::pointer_to(__p as *mut __tree_node___value_type_u32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1de(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ae1d {
    if !__p.is_null() {
        pointer_traits_5202::pointer_to(__p as *mut __tree_node_ae1d)
    } else {
        std::ptr::null_mut::<__tree_node_ae1d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4562(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ae1d {
    if !__p.is_null() {
        pointer_traits_5202::pointer_to(__p as *mut __tree_node_ae1d)
    } else {
        std::ptr::null_mut::<__tree_node_ae1d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9e95(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3baf {
    if !__p.is_null() {
        pointer_traits_2223::pointer_to(__p as *mut __tree_node_3baf)
    } else {
        std::ptr::null_mut::<__tree_node_3baf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91f3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3baf {
    if !__p.is_null() {
        pointer_traits_2223::pointer_to(__p as *mut __tree_node_3baf)
    } else {
        std::ptr::null_mut::<__tree_node_3baf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b6a0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6d9e {
    if !__p.is_null() {
        pointer_traits_7d8c::pointer_to(__p as *mut __tree_node_6d9e)
    } else {
        std::ptr::null_mut::<__tree_node_6d9e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c530(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6d9e {
    if !__p.is_null() {
        pointer_traits_7d8c::pointer_to(__p as *mut __tree_node_6d9e)
    } else {
        std::ptr::null_mut::<__tree_node_6d9e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_52cb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_36ca {
    if !__p.is_null() {
        pointer_traits_2a1d::pointer_to(__p as *mut __tree_node_36ca)
    } else {
        std::ptr::null_mut::<__tree_node_36ca>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d093(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_36ca {
    if !__p.is_null() {
        pointer_traits_2a1d::pointer_to(__p as *mut __tree_node_36ca)
    } else {
        std::ptr::null_mut::<__tree_node_36ca>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_80a1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_97ae {
    if !__p.is_null() {
        pointer_traits_7a04::pointer_to(__p as *mut __tree_node_97ae)
    } else {
        std::ptr::null_mut::<__tree_node_97ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d075(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_97ae {
    if !__p.is_null() {
        pointer_traits_7a04::pointer_to(__p as *mut __tree_node_97ae)
    } else {
        std::ptr::null_mut::<__tree_node_97ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7ff0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6a12 {
    if !__p.is_null() {
        pointer_traits_e6a3::pointer_to(__p as *mut __tree_node_6a12)
    } else {
        std::ptr::null_mut::<__tree_node_6a12>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4078(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6a12 {
    if !__p.is_null() {
        pointer_traits_e6a3::pointer_to(__p as *mut __tree_node_6a12)
    } else {
        std::ptr::null_mut::<__tree_node_6a12>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_719d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_fa79 {
    if !__p.is_null() {
        pointer_traits_9859::pointer_to(__p as *mut __tree_node_fa79)
    } else {
        std::ptr::null_mut::<__tree_node_fa79>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f5c5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_fa79 {
    if !__p.is_null() {
        pointer_traits_9859::pointer_to(__p as *mut __tree_node_fa79)
    } else {
        std::ptr::null_mut::<__tree_node_fa79>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45cc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e1ab {
    if !__p.is_null() {
        pointer_traits_a812::pointer_to(__p as *mut __tree_node_e1ab)
    } else {
        std::ptr::null_mut::<__tree_node_e1ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7f4a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e1ab {
    if !__p.is_null() {
        pointer_traits_a812::pointer_to(__p as *mut __tree_node_e1ab)
    } else {
        std::ptr::null_mut::<__tree_node_e1ab>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd92(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p as *mut __tree_node___value_type_usize_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e414(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_517f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_usize_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_52bd::pointer_to(__p as *mut __tree_node___value_type_usize_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a0f1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9cf2 {
    if !__p.is_null() {
        pointer_traits_a8d1::pointer_to(__p as *mut __tree_node_9cf2)
    } else {
        std::ptr::null_mut::<__tree_node_9cf2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1dc6(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9cf2 {
    if !__p.is_null() {
        pointer_traits_a8d1::pointer_to(__p as *mut __tree_node_9cf2)
    } else {
        std::ptr::null_mut::<__tree_node_9cf2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e9ea(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_43a7 {
    if !__p.is_null() {
        pointer_traits_2fc8::pointer_to(__p as *mut __tree_node_43a7)
    } else {
        std::ptr::null_mut::<__tree_node_43a7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8792(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_43a7 {
    if !__p.is_null() {
        pointer_traits_2fc8::pointer_to(__p as *mut __tree_node_43a7)
    } else {
        std::ptr::null_mut::<__tree_node_43a7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_61be(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f73a {
    if !__p.is_null() {
        pointer_traits_51a6::pointer_to(__p as *mut __tree_node_f73a)
    } else {
        std::ptr::null_mut::<__tree_node_f73a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c11b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f73a {
    if !__p.is_null() {
        pointer_traits_51a6::pointer_to(__p as *mut __tree_node_f73a)
    } else {
        std::ptr::null_mut::<__tree_node_f73a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91d9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_usize_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_8058::pointer_to(__p as *mut __tree_node___value_type_usize_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_766d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_usize_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_8058::pointer_to(__p as *mut __tree_node___value_type_usize_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4146(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5714 {
    if !__p.is_null() {
        pointer_traits_8ebd::pointer_to(__p as *mut __tree_node_5714)
    } else {
        std::ptr::null_mut::<__tree_node_5714>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_234a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5714 {
    if !__p.is_null() {
        pointer_traits_8ebd::pointer_to(__p as *mut __tree_node_5714)
    } else {
        std::ptr::null_mut::<__tree_node_5714>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0612(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_66eb {
    if !__p.is_null() {
        pointer_traits_3bd4::pointer_to(__p as *mut __tree_node_66eb)
    } else {
        std::ptr::null_mut::<__tree_node_66eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a43(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_66eb {
    if !__p.is_null() {
        pointer_traits_3bd4::pointer_to(__p as *mut __tree_node_66eb)
    } else {
        std::ptr::null_mut::<__tree_node_66eb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e75d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b2bc {
    if !__p.is_null() {
        pointer_traits_2189::pointer_to(__p as *mut __tree_node_b2bc)
    } else {
        std::ptr::null_mut::<__tree_node_b2bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_494c(__p: *mut __tree_node_b2bc) -> *mut __tree_node_b2bc {
    if !__p.is_null() { pointer_traits_2189::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_b2bc>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5634(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b2bc {
    if !__p.is_null() {
        pointer_traits_2189::pointer_to(__p as *mut __tree_node_b2bc)
    } else {
        std::ptr::null_mut::<__tree_node_b2bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f54d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8e5b {
    if !__p.is_null() {
        pointer_traits_7e54::pointer_to(__p as *mut __tree_node_8e5b)
    } else {
        std::ptr::null_mut::<__tree_node_8e5b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_28fd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8e5b {
    if !__p.is_null() {
        pointer_traits_7e54::pointer_to(__p as *mut __tree_node_8e5b)
    } else {
        std::ptr::null_mut::<__tree_node_8e5b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b146(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_93b1 {
    if !__p.is_null() {
        pointer_traits_d403::pointer_to(__p as *mut __tree_node_93b1)
    } else {
        std::ptr::null_mut::<__tree_node_93b1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_794e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_93b1 {
    if !__p.is_null() {
        pointer_traits_d403::pointer_to(__p as *mut __tree_node_93b1)
    } else {
        std::ptr::null_mut::<__tree_node_93b1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f586(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c255 {
    if !__p.is_null() {
        pointer_traits_2c22::pointer_to(__p as *mut __tree_node_c255)
    } else {
        std::ptr::null_mut::<__tree_node_c255>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_253d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c255 {
    if !__p.is_null() {
        pointer_traits_2c22::pointer_to(__p as *mut __tree_node_c255)
    } else {
        std::ptr::null_mut::<__tree_node_c255>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a065(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bafa {
    if !__p.is_null() {
        pointer_traits_a8a2::pointer_to(__p as *mut __tree_node_bafa)
    } else {
        std::ptr::null_mut::<__tree_node_bafa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_20f9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bafa {
    if !__p.is_null() {
        pointer_traits_a8a2::pointer_to(__p as *mut __tree_node_bafa)
    } else {
        std::ptr::null_mut::<__tree_node_bafa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58fb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_117c {
    if !__p.is_null() {
        pointer_traits_efb8::pointer_to(__p as *mut __tree_node_117c)
    } else {
        std::ptr::null_mut::<__tree_node_117c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f59a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_117c {
    if !__p.is_null() {
        pointer_traits_efb8::pointer_to(__p as *mut __tree_node_117c)
    } else {
        std::ptr::null_mut::<__tree_node_117c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4b28(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6270 {
    if !__p.is_null() {
        pointer_traits_efda::pointer_to(__p as *mut __tree_node_6270)
    } else {
        std::ptr::null_mut::<__tree_node_6270>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4848(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6270 {
    if !__p.is_null() {
        pointer_traits_efda::pointer_to(__p as *mut __tree_node_6270)
    } else {
        std::ptr::null_mut::<__tree_node_6270>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b941(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_77c2 {
    if !__p.is_null() {
        pointer_traits_9ab1::pointer_to(__p as *mut __tree_node_77c2)
    } else {
        std::ptr::null_mut::<__tree_node_77c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b408(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_77c2 {
    if !__p.is_null() {
        pointer_traits_9ab1::pointer_to(__p as *mut __tree_node_77c2)
    } else {
        std::ptr::null_mut::<__tree_node_77c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_df50(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_81d7 {
    if !__p.is_null() {
        pointer_traits_bcd6::pointer_to(__p as *mut __tree_node_81d7)
    } else {
        std::ptr::null_mut::<__tree_node_81d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c3c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_81d7 {
    if !__p.is_null() {
        pointer_traits_bcd6::pointer_to(__p as *mut __tree_node_81d7)
    } else {
        std::ptr::null_mut::<__tree_node_81d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f2e5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_adf4 {
    if !__p.is_null() {
        pointer_traits_66ae::pointer_to(__p as *mut __tree_node_adf4)
    } else {
        std::ptr::null_mut::<__tree_node_adf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffab(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_adf4 {
    if !__p.is_null() {
        pointer_traits_66ae::pointer_to(__p as *mut __tree_node_adf4)
    } else {
        std::ptr::null_mut::<__tree_node_adf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_75b7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5033 {
    if !__p.is_null() {
        pointer_traits_bd24::pointer_to(__p as *mut __tree_node_5033)
    } else {
        std::ptr::null_mut::<__tree_node_5033>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c783(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5033 {
    if !__p.is_null() {
        pointer_traits_bd24::pointer_to(__p as *mut __tree_node_5033)
    } else {
        std::ptr::null_mut::<__tree_node_5033>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d92e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_eb0c {
    if !__p.is_null() {
        pointer_traits_3071::pointer_to(__p as *mut __tree_node_eb0c)
    } else {
        std::ptr::null_mut::<__tree_node_eb0c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d5a2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_eb0c {
    if !__p.is_null() {
        pointer_traits_3071::pointer_to(__p as *mut __tree_node_eb0c)
    } else {
        std::ptr::null_mut::<__tree_node_eb0c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45b5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_651f {
    if !__p.is_null() {
        pointer_traits_3220::pointer_to(__p as *mut __tree_node_651f)
    } else {
        std::ptr::null_mut::<__tree_node_651f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1040(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_651f {
    if !__p.is_null() {
        pointer_traits_3220::pointer_to(__p as *mut __tree_node_651f)
    } else {
        std::ptr::null_mut::<__tree_node_651f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e29a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_44d3 {
    if !__p.is_null() {
        pointer_traits_26b4::pointer_to(__p as *mut __tree_node_44d3)
    } else {
        std::ptr::null_mut::<__tree_node_44d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b8fa(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_44d3 {
    if !__p.is_null() {
        pointer_traits_26b4::pointer_to(__p as *mut __tree_node_44d3)
    } else {
        std::ptr::null_mut::<__tree_node_44d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_65b4(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_954c {
    if !__p.is_null() {
        pointer_traits_2e49::pointer_to(__p as *mut __tree_node_954c)
    } else {
        std::ptr::null_mut::<__tree_node_954c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8a6d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_954c {
    if !__p.is_null() {
        pointer_traits_2e49::pointer_to(__p as *mut __tree_node_954c)
    } else {
        std::ptr::null_mut::<__tree_node_954c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7fb3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_73f1 {
    if !__p.is_null() {
        pointer_traits_00cb::pointer_to(__p as *mut __tree_node_73f1)
    } else {
        std::ptr::null_mut::<__tree_node_73f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4325(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_73f1 {
    if !__p.is_null() {
        pointer_traits_00cb::pointer_to(__p as *mut __tree_node_73f1)
    } else {
        std::ptr::null_mut::<__tree_node_73f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7e80(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3bdf {
    if !__p.is_null() {
        pointer_traits_70fe::pointer_to(__p as *mut __tree_node_3bdf)
    } else {
        std::ptr::null_mut::<__tree_node_3bdf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4a0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3bdf {
    if !__p.is_null() {
        pointer_traits_70fe::pointer_to(__p as *mut __tree_node_3bdf)
    } else {
        std::ptr::null_mut::<__tree_node_3bdf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_60e1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ba8e {
    if !__p.is_null() {
        pointer_traits_bb97::pointer_to(__p as *mut __tree_node_ba8e)
    } else {
        std::ptr::null_mut::<__tree_node_ba8e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_19d9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ba8e {
    if !__p.is_null() {
        pointer_traits_bb97::pointer_to(__p as *mut __tree_node_ba8e)
    } else {
        std::ptr::null_mut::<__tree_node_ba8e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2f60(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5e68 {
    if !__p.is_null() {
        pointer_traits_3eab::pointer_to(__p as *mut __tree_node_5e68)
    } else {
        std::ptr::null_mut::<__tree_node_5e68>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ab5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5e68 {
    if !__p.is_null() {
        pointer_traits_3eab::pointer_to(__p as *mut __tree_node_5e68)
    } else {
        std::ptr::null_mut::<__tree_node_5e68>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4014(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a021 {
    if !__p.is_null() {
        pointer_traits_4769::pointer_to(__p as *mut __tree_node_a021)
    } else {
        std::ptr::null_mut::<__tree_node_a021>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3667(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a021 {
    if !__p.is_null() {
        pointer_traits_4769::pointer_to(__p as *mut __tree_node_a021)
    } else {
        std::ptr::null_mut::<__tree_node_a021>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_064b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3428 {
    if !__p.is_null() {
        pointer_traits_0af0::pointer_to(__p as *mut __tree_node_3428)
    } else {
        std::ptr::null_mut::<__tree_node_3428>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a520(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3428 {
    if !__p.is_null() {
        pointer_traits_0af0::pointer_to(__p as *mut __tree_node_3428)
    } else {
        std::ptr::null_mut::<__tree_node_3428>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82f2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bd7b {
    if !__p.is_null() {
        pointer_traits_2bae::pointer_to(__p as *mut __tree_node_bd7b)
    } else {
        std::ptr::null_mut::<__tree_node_bd7b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f869(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bd7b {
    if !__p.is_null() {
        pointer_traits_2bae::pointer_to(__p as *mut __tree_node_bd7b)
    } else {
        std::ptr::null_mut::<__tree_node_bd7b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1b5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_47e4 {
    if !__p.is_null() {
        pointer_traits_937e::pointer_to(__p as *mut __tree_node_47e4)
    } else {
        std::ptr::null_mut::<__tree_node_47e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d3d5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_47e4 {
    if !__p.is_null() {
        pointer_traits_937e::pointer_to(__p as *mut __tree_node_47e4)
    } else {
        std::ptr::null_mut::<__tree_node_47e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c1fa(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2807 {
    if !__p.is_null() {
        pointer_traits_5da7::pointer_to(__p as *mut __tree_node_2807)
    } else {
        std::ptr::null_mut::<__tree_node_2807>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9dc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2807 {
    if !__p.is_null() {
        pointer_traits_5da7::pointer_to(__p as *mut __tree_node_2807)
    } else {
        std::ptr::null_mut::<__tree_node_2807>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2404(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d1cc {
    if !__p.is_null() {
        pointer_traits_e1e3::pointer_to(__p as *mut __tree_node_d1cc)
    } else {
        std::ptr::null_mut::<__tree_node_d1cc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a98c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d1cc {
    if !__p.is_null() {
        pointer_traits_e1e3::pointer_to(__p as *mut __tree_node_d1cc)
    } else {
        std::ptr::null_mut::<__tree_node_d1cc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ab7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2cbb {
    if !__p.is_null() {
        pointer_traits_ad90::pointer_to(__p as *mut __tree_node_2cbb)
    } else {
        std::ptr::null_mut::<__tree_node_2cbb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_037e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2cbb {
    if !__p.is_null() {
        pointer_traits_ad90::pointer_to(__p as *mut __tree_node_2cbb)
    } else {
        std::ptr::null_mut::<__tree_node_2cbb>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_25bf(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_084e {
    if !__p.is_null() {
        pointer_traits_de7f::pointer_to(__p as *mut __tree_node_084e)
    } else {
        std::ptr::null_mut::<__tree_node_084e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3d24(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_084e {
    if !__p.is_null() {
        pointer_traits_de7f::pointer_to(__p as *mut __tree_node_084e)
    } else {
        std::ptr::null_mut::<__tree_node_084e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1638(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_384f {
    if !__p.is_null() {
        pointer_traits_869c::pointer_to(__p as *mut __tree_node_384f)
    } else {
        std::ptr::null_mut::<__tree_node_384f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c58c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_384f {
    if !__p.is_null() {
        pointer_traits_869c::pointer_to(__p as *mut __tree_node_384f)
    } else {
        std::ptr::null_mut::<__tree_node_384f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a03d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_967c {
    if !__p.is_null() {
        __Cr_pointer_traits_6895_46895::pointer_to(__p as *mut __tree_node_967c)
    } else {
        std::ptr::null_mut::<__tree_node_967c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f793(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_967c {
    if !__p.is_null() {
        __Cr_pointer_traits_6895_46895::pointer_to(__p as *mut __tree_node_967c)
    } else {
        std::ptr::null_mut::<__tree_node_967c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b8e6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_685b {
    if !__p.is_null() {
        pointer_traits_da47::pointer_to(__p as *mut __tree_node_685b)
    } else {
        std::ptr::null_mut::<__tree_node_685b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4907(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_685b {
    if !__p.is_null() {
        pointer_traits_da47::pointer_to(__p as *mut __tree_node_685b)
    } else {
        std::ptr::null_mut::<__tree_node_685b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d8d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_00c2 {
    if !__p.is_null() {
        pointer_traits_d512::pointer_to(__p as *mut __tree_node_00c2)
    } else {
        std::ptr::null_mut::<__tree_node_00c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b77e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_00c2 {
    if !__p.is_null() {
        pointer_traits_d512::pointer_to(__p as *mut __tree_node_00c2)
    } else {
        std::ptr::null_mut::<__tree_node_00c2>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e4ee(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f711 {
    if !__p.is_null() {
        pointer_traits_c313::pointer_to(__p as *mut __tree_node_f711)
    } else {
        std::ptr::null_mut::<__tree_node_f711>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4cb3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f711 {
    if !__p.is_null() {
        pointer_traits_c313::pointer_to(__p as *mut __tree_node_f711)
    } else {
        std::ptr::null_mut::<__tree_node_f711>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efaa(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e44b {
    if !__p.is_null() {
        pointer_traits_522b::pointer_to(__p as *mut __tree_node_e44b)
    } else {
        std::ptr::null_mut::<__tree_node_e44b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ae55(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e44b {
    if !__p.is_null() {
        pointer_traits_522b::pointer_to(__p as *mut __tree_node_e44b)
    } else {
        std::ptr::null_mut::<__tree_node_e44b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1358(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f220 {
    if !__p.is_null() {
        pointer_traits_e2ef::pointer_to(__p as *mut __tree_node_f220)
    } else {
        std::ptr::null_mut::<__tree_node_f220>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f445(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_47d6 {
    if !__p.is_null() {
        pointer_traits_8bbb::pointer_to(__p as *mut __tree_node_47d6)
    } else {
        std::ptr::null_mut::<__tree_node_47d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_41c9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_47d6 {
    if !__p.is_null() {
        pointer_traits_8bbb::pointer_to(__p as *mut __tree_node_47d6)
    } else {
        std::ptr::null_mut::<__tree_node_47d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad4e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d317 {
    if !__p.is_null() {
        pointer_traits_154b::pointer_to(__p as *mut __tree_node_d317)
    } else {
        std::ptr::null_mut::<__tree_node_d317>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5fdd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d317 {
    if !__p.is_null() {
        pointer_traits_154b::pointer_to(__p as *mut __tree_node_d317)
    } else {
        std::ptr::null_mut::<__tree_node_d317>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1136(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d506 {
    if !__p.is_null() {
        pointer_traits_8d99::pointer_to(__p as *mut __tree_node_d506)
    } else {
        std::ptr::null_mut::<__tree_node_d506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce31(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d506 {
    if !__p.is_null() {
        pointer_traits_8d99::pointer_to(__p as *mut __tree_node_d506)
    } else {
        std::ptr::null_mut::<__tree_node_d506>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2b8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8291 {
    if !__p.is_null() {
        pointer_traits_42d3::pointer_to(__p as *mut __tree_node_8291)
    } else {
        std::ptr::null_mut::<__tree_node_8291>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d0c7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8291 {
    if !__p.is_null() {
        pointer_traits_42d3::pointer_to(__p as *mut __tree_node_8291)
    } else {
        std::ptr::null_mut::<__tree_node_8291>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_216f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b09d {
    if !__p.is_null() {
        pointer_traits_726a::pointer_to(__p as *mut __tree_node_b09d)
    } else {
        std::ptr::null_mut::<__tree_node_b09d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_744b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b09d {
    if !__p.is_null() {
        pointer_traits_726a::pointer_to(__p as *mut __tree_node_b09d)
    } else {
        std::ptr::null_mut::<__tree_node_b09d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96c9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bb96 {
    if !__p.is_null() {
        pointer_traits_81d3::pointer_to(__p as *mut __tree_node_bb96)
    } else {
        std::ptr::null_mut::<__tree_node_bb96>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_388a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bb96 {
    if !__p.is_null() {
        pointer_traits_81d3::pointer_to(__p as *mut __tree_node_bb96)
    } else {
        std::ptr::null_mut::<__tree_node_bb96>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a4f5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8293 {
    if !__p.is_null() {
        pointer_traits_c6ef::pointer_to(__p as *mut __tree_node_8293)
    } else {
        std::ptr::null_mut::<__tree_node_8293>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f0f3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8293 {
    if !__p.is_null() {
        pointer_traits_c6ef::pointer_to(__p as *mut __tree_node_8293)
    } else {
        std::ptr::null_mut::<__tree_node_8293>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6f87(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1af7 {
    if !__p.is_null() {
        pointer_traits_d794::pointer_to(__p as *mut __tree_node_1af7)
    } else {
        std::ptr::null_mut::<__tree_node_1af7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5463(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1af7 {
    if !__p.is_null() {
        pointer_traits_d794::pointer_to(__p as *mut __tree_node_1af7)
    } else {
        std::ptr::null_mut::<__tree_node_1af7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f97f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_817c {
    if !__p.is_null() {
        pointer_traits_1f3b::pointer_to(__p as *mut __tree_node_817c)
    } else {
        std::ptr::null_mut::<__tree_node_817c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6dab(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_817c {
    if !__p.is_null() {
        pointer_traits_1f3b::pointer_to(__p as *mut __tree_node_817c)
    } else {
        std::ptr::null_mut::<__tree_node_817c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd1b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_97bc {
    if !__p.is_null() {
        pointer_traits_b591::pointer_to(__p as *mut __tree_node_97bc)
    } else {
        std::ptr::null_mut::<__tree_node_97bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b040(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_97bc {
    if !__p.is_null() {
        pointer_traits_b591::pointer_to(__p as *mut __tree_node_97bc)
    } else {
        std::ptr::null_mut::<__tree_node_97bc>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e038(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_bc6c {
    if !__p.is_null() {
        pointer_traits_c761::pointer_to(__p as *mut __tree_node_bc6c)
    } else {
        std::ptr::null_mut::<__tree_node_bc6c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c23(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_bc6c {
    if !__p.is_null() {
        pointer_traits_c761::pointer_to(__p as *mut __tree_node_bc6c)
    } else {
        std::ptr::null_mut::<__tree_node_bc6c>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b582(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4a0d {
    if !__p.is_null() {
        pointer_traits_c132::pointer_to(__p as *mut __tree_node_4a0d)
    } else {
        std::ptr::null_mut::<__tree_node_4a0d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_015c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4a0d {
    if !__p.is_null() {
        pointer_traits_c132::pointer_to(__p as *mut __tree_node_4a0d)
    } else {
        std::ptr::null_mut::<__tree_node_4a0d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c831(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_daaa {
    if !__p.is_null() {
        pointer_traits_b1fa::pointer_to(__p as *mut __tree_node_daaa)
    } else {
        std::ptr::null_mut::<__tree_node_daaa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_29a4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_daaa {
    if !__p.is_null() {
        pointer_traits_b1fa::pointer_to(__p as *mut __tree_node_daaa)
    } else {
        std::ptr::null_mut::<__tree_node_daaa>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d23e(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d314 {
    if !__p.is_null() {
        pointer_traits_6838::pointer_to(__p as *mut __tree_node_d314)
    } else {
        std::ptr::null_mut::<__tree_node_d314>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1760(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d314 {
    if !__p.is_null() {
        pointer_traits_6838::pointer_to(__p as *mut __tree_node_d314)
    } else {
        std::ptr::null_mut::<__tree_node_d314>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1ffc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a2d9 {
    if !__p.is_null() {
        pointer_traits_b6f9::pointer_to(__p as *mut __tree_node_a2d9)
    } else {
        std::ptr::null_mut::<__tree_node_a2d9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ad05(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a2d9 {
    if !__p.is_null() {
        pointer_traits_b6f9::pointer_to(__p as *mut __tree_node_a2d9)
    } else {
        std::ptr::null_mut::<__tree_node_a2d9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bb54(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_9127 {
    if !__p.is_null() {
        pointer_traits_f8f2::pointer_to(__p as *mut __tree_node_9127)
    } else {
        std::ptr::null_mut::<__tree_node_9127>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6834(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_9127 {
    if !__p.is_null() {
        pointer_traits_f8f2::pointer_to(__p as *mut __tree_node_9127)
    } else {
        std::ptr::null_mut::<__tree_node_9127>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d10c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e851 {
    if !__p.is_null() {
        pointer_traits_0b75::pointer_to(__p as *mut __tree_node_e851)
    } else {
        std::ptr::null_mut::<__tree_node_e851>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4763(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e851 {
    if !__p.is_null() {
        pointer_traits_0b75::pointer_to(__p as *mut __tree_node_e851)
    } else {
        std::ptr::null_mut::<__tree_node_e851>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_795b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_b6a4 {
    if !__p.is_null() {
        pointer_traits_27bc::pointer_to(__p as *mut __tree_node_b6a4)
    } else {
        std::ptr::null_mut::<__tree_node_b6a4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82de(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b6a4 {
    if !__p.is_null() {
        pointer_traits_27bc::pointer_to(__p as *mut __tree_node_b6a4)
    } else {
        std::ptr::null_mut::<__tree_node_b6a4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_633c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2b94 {
    if !__p.is_null() {
        pointer_traits_93e8::pointer_to(__p as *mut __tree_node_2b94)
    } else {
        std::ptr::null_mut::<__tree_node_2b94>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7624(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2b94 {
    if !__p.is_null() {
        pointer_traits_93e8::pointer_to(__p as *mut __tree_node_2b94)
    } else {
        std::ptr::null_mut::<__tree_node_2b94>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc87(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3e1f {
    if !__p.is_null() {
        pointer_traits_8dd1::pointer_to(__p as *mut __tree_node_3e1f)
    } else {
        std::ptr::null_mut::<__tree_node_3e1f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aad5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3e1f {
    if !__p.is_null() {
        pointer_traits_8dd1::pointer_to(__p as *mut __tree_node_3e1f)
    } else {
        std::ptr::null_mut::<__tree_node_3e1f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8981(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_020e {
    if !__p.is_null() {
        pointer_traits_53d3::pointer_to(__p as *mut __tree_node_020e)
    } else {
        std::ptr::null_mut::<__tree_node_020e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_767b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_020e {
    if !__p.is_null() {
        pointer_traits_53d3::pointer_to(__p as *mut __tree_node_020e)
    } else {
        std::ptr::null_mut::<__tree_node_020e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2b50(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_shared_ptr_NativeModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_5058::pointer_to(__p as *mut __tree_node_shared_ptr_NativeModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_shared_ptr_NativeModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dbf9(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ff5(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_82055(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e3fa(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_string_view_void_ptr {
    if !__p.is_null() {
        pointer_traits_f82d::pointer_to(__p as *mut __tree_node_string_view_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_string_view_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4190(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_7918::pointer_to(__p as *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_tuple_ValueNode_ptr_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba8d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_7918::pointer_to(__p as *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_tuple_ValueNode_ptr_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76e2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c94d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c4a7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_usize_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_usize_void_ptr_ptr::pointer_to(__p as *mut __tree_node_usize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_usize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_34fd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_AddressRegion_void_ptr {
    if !__p.is_null() {
        pointer_traits_42b8::pointer_to(__p as *mut __tree_node_AddressRegion_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_AddressRegion_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_89db(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_AddressRegion_void_ptr {
    if !__p.is_null() {
        pointer_traits_42b8::pointer_to(__p as *mut __tree_node_AddressRegion_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_AddressRegion_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_96de(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Builtin_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_Builtin_void_ptr_ptr::pointer_to(__p as *mut __tree_node_Builtin_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Builtin_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_288f(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Builtin_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_Builtin_void_ptr_ptr::pointer_to(__p as *mut __tree_node_Builtin_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Builtin_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3397(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ElementsKind_void_ptr {
    if !__p.is_null() {
        pointer_traits_0f86::pointer_to(__p as *mut __tree_node_ElementsKind_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ElementsKind_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ac90(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_ElementsKind_void_ptr {
    if !__p.is_null() {
        pointer_traits_0f86::pointer_to(__p as *mut __tree_node_ElementsKind_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ElementsKind_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8aeb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_aec3::pointer_to(__p as *mut __tree_node_Handle_SourceTextModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Handle_SourceTextModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c0b0(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
    if !__p.is_null() {
        pointer_traits_aec3::pointer_to(__p as *mut __tree_node_Handle_SourceTextModule_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Handle_SourceTextModule_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d41(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_06d8a,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_06d8a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_035d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_06d8a {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_3e4f5::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_06d8a,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_06d8a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_26bd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_b157e,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_b157e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd3c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_b157e {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_c1f32::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_b157e,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_b157e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0655(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_9b7e3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0d0c(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_9b7e3 {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_143c0::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_9b7e3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_333a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_0e26b,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_0e26b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_313d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __Cr___tree_node_Segment_void_ptr_0e26b {
    if !__p.is_null() {
        __Cr_pointer_traits___tree_node_Segment_void_ptr_ptr_15fc6::pointer_to(
            __p as *mut __Cr___tree_node_Segment_void_ptr_0e26b,
        )
    } else {
        std::ptr::null_mut::<__Cr___tree_node_Segment_void_ptr_0e26b>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdcd(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Tagged_AccessorPair_void_ptr {
    if !__p.is_null() {
        pointer_traits_9307::pointer_to(__p as *mut __tree_node_Tagged_AccessorPair_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Tagged_AccessorPair_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b650(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Variable_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_38ee::pointer_to(__p as *mut __tree_node_Variable_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Variable_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_467b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Impl_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3a61::pointer_to(__p as *mut __tree_node_Impl_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Impl_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c369(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Impl_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3a61::pointer_to(__p as *mut __tree_node_Impl_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Impl_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_45e0(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    if !__p.is_null() {
        pointer_traits_a789::pointer_to(__p as *mut __tree_node_InstructionOperand_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InstructionOperand_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1f9d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    if !__p.is_null() {
        pointer_traits_a789::pointer_to(__p as *mut __tree_node_InstructionOperand_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InstructionOperand_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d323(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Candidate_void_ptr {
    if !__p.is_null() {
        pointer_traits_3932::pointer_to(__p as *mut __tree_node_Candidate_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Candidate_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0742(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Candidate_void_ptr {
    if !__p.is_null() {
        pointer_traits_3932::pointer_to(__p as *mut __tree_node_Candidate_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Candidate_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4504(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p as *mut __tree_node_LiveRange_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ae76(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_535d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_LiveRange_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_57f8::pointer_to(__p as *mut __tree_node_LiveRange_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_LiveRange_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffbc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_fb41::pointer_to(__p as *mut __tree_node_Node_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_05ac(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_fb41::pointer_to(__p as *mut __tree_node_Node_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_98e7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_RpoNumber_void_ptr {
    if !__p.is_null() {
        pointer_traits_8b9e::pointer_to(__p as *mut __tree_node_RpoNumber_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RpoNumber_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4225(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_RpoNumber_void_ptr {
    if !__p.is_null() {
        pointer_traits_8b9e::pointer_to(__p as *mut __tree_node_RpoNumber_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RpoNumber_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ffe6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_OpIndex_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_OpIndex_void_ptr_ptr::pointer_to(__p as *mut __tree_node_OpIndex_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_OpIndex_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d668(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_OpIndex_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_OpIndex_void_ptr_ptr::pointer_to(__p as *mut __tree_node_OpIndex_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_OpIndex_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4fc5(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
    if !__p.is_null() {
        pointer_traits_034b::pointer_to(__p as *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_StoreLoadInfo_StoreOp_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd49(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
    if !__p.is_null() {
        pointer_traits_034b::pointer_to(__p as *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_StoreLoadInfo_StoreOp_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_70d6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3042::pointer_to(__p as *mut __tree_node_BasicBlock_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasicBlock_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4438(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_BasicBlock_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_3042::pointer_to(__p as *mut __tree_node_BasicBlock_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasicBlock_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_579b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_58da::pointer_to(__p as *mut __tree_node_InlinedAllocation_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InlinedAllocation_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6cb6(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_58da::pointer_to(__p as *mut __tree_node_InlinedAllocation_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_InlinedAllocation_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cc8d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_PropertyKey_void_ptr {
    if !__p.is_null() {
        pointer_traits_4e04::pointer_to(__p as *mut __tree_node_PropertyKey_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_PropertyKey_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e797(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_PropertyKey_void_ptr {
    if !__p.is_null() {
        pointer_traits_4e04::pointer_to(__p as *mut __tree_node_PropertyKey_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_PropertyKey_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c9bb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ValueNode_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d6d9::pointer_to(__p as *mut __tree_node_ValueNode_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ValueNode_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c45d(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_ValueNode_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_d6d9::pointer_to(__p as *mut __tree_node_ValueNode_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_ValueNode_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f442(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_String16_void_ptr {
    if !__p.is_null() {
        pointer_traits_b9f2::pointer_to(__p as *mut __tree_node_String16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_String16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_19ed(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_String16_void_ptr {
    if !__p.is_null() {
        pointer_traits_b9f2::pointer_to(__p as *mut __tree_node_String16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_String16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2cec(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_void_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_f2d2::pointer_to(__p as *mut __tree_node_void_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_void_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_35a2(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_void_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_f2d2::pointer_to(__p as *mut __tree_node_void_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_void_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_12b9(__p: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d880(
    __p: *mut __tree_node_const_MemoryChunk_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2072(__p: *mut __tree_node_3144) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_707c(
    __p: *mut __tree_node_const_Block_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f299(
    __p: *mut __tree_node_HeapObjectHeader_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2416(
    __p: *mut __tree_node_WeakCallbackItem_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_34f4(__p: *mut __tree_node_i32_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9c1d(__p: *mut __tree_node_1f21) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_556a(__p: *mut __tree_node_8e2d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_90bd(__p: *mut __tree_node_b1f7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2df(__p: *mut __tree_node_c9a1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0e18(__p: *mut __tree_node_b6f5) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d61(__p: *mut __tree_node_a337) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f9b(__p: *mut __tree_node_a66a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f6f(__p: *mut __tree_node_d3eb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_802d(
    __p: *mut __tree_node___value_type_f64_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_562e(__p: *mut __tree_node_53ab) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c79a(__p: *mut __tree_node_cc8f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
    __p: *mut __tree_node___value_type_i32_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9562(__p: *mut __tree_node_84b9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_efb5(__p: *mut __tree_node_11e7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_055e(__p: *mut __tree_node_6134) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0096(__p: *mut __tree_node_f713) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0bf7(__p: *mut __tree_node_59ea) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_31b1(__p: *mut __tree_node_ebeb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2ff(__p: *mut __tree_node_b798) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_95c0(__p: *mut __tree_node_3004) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e32b(__p: *mut __tree_node_d1ff) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4558(__p: *mut __tree_node_48d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fbce(__p: *mut __tree_node_732c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77ca(__p: *mut __tree_node_5666) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cbd(__p: *mut __tree_node_24fd) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fb15(__p: *mut __tree_node_8be6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74dd(__p: *mut __tree_node_1ad7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_84c2(__p: *mut __tree_node_9c0f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_679a(__p: *mut __tree_node_05fb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fc0d(__p: *mut __tree_node_4ae9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6c99(__p: *mut __tree_node_b17c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_980d(__p: *mut __tree_node_7b5e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5c7e(__p: *mut __tree_node_8aee) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7a5(__p: *mut __tree_node_3008) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_daac(__p: *mut __tree_node_5333) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2d41(__p: *mut __tree_node_6ae1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2304(__p: *mut __tree_node_a56f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed7e(__p: *mut __tree_node_b63b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_484e(__p: *mut __tree_node_7f6d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0740(__p: *mut __tree_node_dafc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0702(__p: *mut __tree_node_efc7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8692(__p: *mut __tree_node_8f77) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f883(__p: *mut __tree_node_2ade) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0c30(__p: *mut __tree_node_8b9f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f160(__p: *mut __tree_node_a0cb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_89fb(__p: *mut __tree_node_73e4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_61f8(
    __p: *mut __tree_node___value_type_u8_u8_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9dd(
    __p: *mut __tree_node___value_type_u32_bool_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f07b(
    __p: *mut __tree_node___value_type_u32_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_caf7(
    __p: *mut __tree_node___value_type_u32_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c452(__p: *mut __tree_node_0184) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5bda(__p: *mut __tree_node_9f1a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6191(__p: *mut __tree_node_0f1e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58f7(
    __p: *mut __tree_node___value_type_u32_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_18be(__p: *mut __tree_node_ae1d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4da5(__p: *mut __tree_node_3baf) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_44dd(__p: *mut __tree_node_6d9e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1d3(__p: *mut __tree_node_36ca) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b301(__p: *mut __tree_node_97ae) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba17(__p: *mut __tree_node_6a12) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a198(__p: *mut __tree_node_fa79) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1b9b(__p: *mut __tree_node_e1ab) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a002(
    __p: *mut __tree_node___value_type_usize_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e70e(__p: *mut __tree_node_9cf2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8e5(__p: *mut __tree_node_43a7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b13d(__p: *mut __tree_node_f73a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a6e(
    __p: *mut __tree_node___value_type_usize_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_744c(__p: *mut __tree_node_5714) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_257a(__p: *mut __tree_node_66eb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fd4(__p: *mut __tree_node_b2bc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdde(__p: *mut __tree_node_8e5b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a2a(__p: *mut __tree_node_93b1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0da6(__p: *mut __tree_node_c255) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1830(__p: *mut __tree_node_bafa) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2990(__p: *mut __tree_node_117c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64a5(__p: *mut __tree_node_6270) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76c4(__p: *mut __tree_node_77c2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a253(__p: *mut __tree_node_81d7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_82f3(__p: *mut __tree_node_adf4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a824(__p: *mut __tree_node_5033) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_547b(__p: *mut __tree_node_eb0c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0506(__p: *mut __tree_node_651f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b5ad(__p: *mut __tree_node_44d3) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e876(__p: *mut __tree_node_954c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fdd0(__p: *mut __tree_node_73f1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce74(__p: *mut __tree_node_3bdf) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8fd5(__p: *mut __tree_node_ba8e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_be2a(__p: *mut __tree_node_5e68) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a0a6(__p: *mut __tree_node_a021) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a3d(__p: *mut __tree_node_3428) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_85f3(__p: *mut __tree_node_bd7b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa4f(__p: *mut __tree_node_47e4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1fe1(__p: *mut __tree_node_2807) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_833c(__p: *mut __tree_node_d1cc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_610b(__p: *mut __tree_node_2cbb) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6798(__p: *mut __tree_node_084e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_52e5(__p: *mut __tree_node_384f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_20a2(__p: *mut __tree_node_967c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8338(__p: *mut __tree_node_685b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c77a(__p: *mut __tree_node_00c2) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_05f7(__p: *mut __tree_node_f711) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d6f4(__p: *mut __tree_node_e44b) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a53(__p: *mut __tree_node_47d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4be3(__p: *mut __tree_node_d317) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f168(__p: *mut __tree_node_d506) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1444(__p: *mut __tree_node_8291) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0cd8(__p: *mut __tree_node_b09d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a6a6(__p: *mut __tree_node_bb96) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f893(__p: *mut __tree_node_8293) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5098(__p: *mut __tree_node_1af7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6d03(__p: *mut __tree_node_817c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d37d(__p: *mut __tree_node_97bc) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f811(__p: *mut __tree_node_bc6c) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d49(__p: *mut __tree_node_4a0d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7fe(__p: *mut __tree_node_daaa) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d4c(__p: *mut __tree_node_d314) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bbe0(__p: *mut __tree_node_a2d9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4ab5(__p: *mut __tree_node_9127) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aeba(__p: *mut __tree_node_e851) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5cc0(__p: *mut __tree_node_b6a4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_882b(__p: *mut __tree_node_2b94) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ab37(__p: *mut __tree_node_3e1f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ea1(__p: *mut __tree_node_020e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c22d(
    __p: *mut __tree_node_shared_ptr_NativeModule_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6ef7(
    __p: *mut __tree_node_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4075(
    __p: *mut __tree_node_string_view_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f063(
    __p: *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_908c(__p: *mut __tree_node_u32_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9485(__p: *mut __tree_node_usize_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f026(
    __p: *mut __tree_node_AddressRegion_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_163d(
    __p: *mut __tree_node_Builtin_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_da6c(
    __p: *mut __tree_node_ElementsKind_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1d31(
    __p: *mut __tree_node_Handle_SourceTextModule_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bf66(
    __p: *mut __Cr___tree_node_Segment_void_ptr_06d8a,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aecd(
    __p: *mut __Cr___tree_node_Segment_void_ptr_b157e,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a5e(
    __p: *mut __Cr___tree_node_Segment_void_ptr_9b7e3,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_adbb(
    __p: *mut __Cr___tree_node_Segment_void_ptr_0e26b,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8ebe(
    __p: *mut __tree_node_Tagged_AccessorPair_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_459f(
    __p: *mut __tree_node_Variable_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_058e(
    __p: *mut __tree_node_Impl_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ee7(
    __p: *mut __tree_node_InstructionOperand_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_17c9(
    __p: *mut __tree_node_Candidate_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0081(
    __p: *mut __tree_node_LiveRange_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a8da(
    __p: *mut __tree_node_Node_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cdfc(
    __p: *mut __tree_node_RpoNumber_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b963(
    __p: *mut __tree_node_OpIndex_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_504b(
    __p: *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ddce___tree_node_BasicBlock_ptr_void_ptr_ptr_ref(
    __p: *mut __tree_node_BasicBlock_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a76c(
    __p: *mut __tree_node_InlinedAllocation_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b2d0(
    __p: *mut __tree_node_PropertyKey_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d8b(
    __p: *mut __tree_node_ValueNode_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c804(
    __p: *mut __tree_node_String16_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_111f(
    __p: *mut __tree_node_void_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
