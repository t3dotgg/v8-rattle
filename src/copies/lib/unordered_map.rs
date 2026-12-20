// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_value::Value;
use crate::lib::__functional::hash::{__Cr___hash_impl_caa6d, __Cr___hash_impl_f4add, __Cr_hash_1c9ed};
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, equal_to_JSDispatchHandle, equal_to_pair_i32_i32, equal_to_pair_i32_i8, equal_to_pair_isize_i8,
};
use crate::lib::__hash_table::{
    __hash_const_iterator, __hash_const_iterator_19ab, __hash_const_iterator_8b50, __hash_iterator,
    __hash_iterator_004f, __hash_iterator_2436, __hash_iterator_2618, __hash_iterator_2d35, __hash_iterator_621f,
    __hash_iterator_65d5, __hash_iterator_7535, __hash_iterator_7b5b, __hash_iterator_b114, __hash_iterator_b9d3,
    __hash_iterator_d6f5, __hash_iterator_ffdf, __hash_node_057e, __hash_node_0ddd, __hash_node_105c, __hash_node_1ab5,
    __hash_node_301c, __hash_node_3fde, __hash_node_4254, __hash_node_4776, __hash_node_4a64, __hash_node_55d5,
    __hash_node_604b, __hash_node_7906, __hash_node_7c4a, __hash_node_7fb2, __hash_node_8afb, __hash_node_8ce2,
    __hash_node_922c, __hash_node_9506, __hash_node_9a32, __hash_node_b6b4, __hash_node_baea, __hash_node_be0e,
    __hash_node_d494, __hash_node_e3c2, __hash_node_f2e5, __hash_node_f869, __hash_table_00f3, __hash_table_011e,
    __hash_table_03b1, __hash_table_03b9, __hash_table_0467, __hash_table_070f, __hash_table_0adc, __hash_table_0bbf,
    __hash_table_0ff6, __hash_table_101e, __hash_table_1052, __hash_table_11ef, __hash_table_1242, __hash_table_12b4,
    __hash_table_1382, __hash_table_16e8, __hash_table_1832, __hash_table_1a49, __hash_table_1af9, __hash_table_1b2b,
    __hash_table_1c7b, __hash_table_1e0f, __hash_table_1e69, __hash_table_2024, __hash_table_203c, __hash_table_212d,
    __hash_table_2529, __hash_table_252c, __hash_table_2945, __hash_table_2a24, __hash_table_2a2a, __hash_table_2ec4,
    __hash_table_327a, __hash_table_35a9, __hash_table_36f8, __hash_table_377b, __hash_table_3ef3, __hash_table_3f4f,
    __hash_table_4086, __hash_table_43eb, __hash_table_44bf, __hash_table_4568, __hash_table_4784, __hash_table_485b,
    __hash_table_4ac0, __hash_table_4b22, __hash_table_5e05, __hash_table_5f4a, __hash_table_5fe5, __hash_table_6326,
    __hash_table_64e0, __hash_table_660f, __hash_table_6669, __hash_table_6725, __hash_table_6b60, __hash_table_6d31,
    __hash_table_6f27, __hash_table_707d, __hash_table_749a, __hash_table_789d, __hash_table_7a35, __hash_table_7d97,
    __hash_table_87dd, __hash_table_88c8, __hash_table_89cd, __hash_table_8b75, __hash_table_911c, __hash_table_9120,
    __hash_table_94d4, __hash_table_9597, __hash_table_95f8, __hash_table_9b45, __hash_table_9b5e, __hash_table_a41f,
    __hash_table_a850, __hash_table_aa70, __hash_table_ab3d, __hash_table_acd9, __hash_table_b105, __hash_table_b4cd,
    __hash_table_b5ba, __hash_table_b6ed, __hash_table_b91f, __hash_table_bb43, __hash_table_bda6, __hash_table_bdc2,
    __hash_table_bec4, __hash_table_c325, __hash_table_c4d3, __hash_table_c6ac, __hash_table_c9aa, __hash_table_cb22,
    __hash_table_cd96, __hash_table_d300, __hash_table_d6d7, __hash_table_d854, __hash_table_e190, __hash_table_e1fc,
    __hash_table_e274, __hash_table_e5af, __hash_table_e7d5, __hash_table_e94e, __hash_table_ee0a, __hash_table_ee5b,
    __hash_table_ef08, __hash_table_efee, __hash_table_f48a, __hash_table_f5f8, __hash_table_fd44, __hash_table_fd5f,
    __hash_table_ff4b,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_4834, unique_ptr_BytecodeSequenceNode, unique_ptr_DebugSideTable, unique_ptr_NativeModuleInfo,
    unique_ptr_TypedSlots, unique_ptr_b4f2, unique_ptr_i8_array,
};
use crate::lib::__utility::pair::{
    pair, pair_0776, pair_0a11, pair_0cf4, pair_159c, pair_1640, pair_1db8, pair_2018, pair_214f, pair_23c3, pair_2c12,
    pair_2cea, pair_2f1f, pair_3228, pair_3543, pair_3c89, pair_3d0e, pair_4263, pair_42ca, pair_46cf, pair_4701,
    pair_4a63, pair_4b6f, pair_4e26, pair_52da, pair_5493, pair_54ef, pair_56cd, pair_58a8, pair_5c6c, pair_5d90,
    pair_6185, pair_694a, pair_7718, pair_7e8a, pair_82de, pair_8c02, pair_8dfa, pair_90a3, pair_90cb, pair_9265,
    pair_9e1e, pair_Handle_String__Handle_Cell, pair_a0e8, pair_a696, pair_aed1, pair_b12d, pair_b434, pair_b4d4,
    pair_c835, pair_cad7, pair_cd0e, pair_const_Handle_HeapObject_usize, pair_const_JSDispatchHandle_u32,
    pair_const_RpoNumber_2ac4, pair_const_Tagged_Map_7408, pair_const_i32_534b, pair_const_i32_71f1,
    pair_const_pair_i32_i32_i32, pair_const_pair_i32_i8_Node_ptr, pair_const_pair_isize_i8_Node_ptr,
    pair_const_void_ptr_c98d, pair_d0f6, pair_d8d8, pair_d901, pair_d998, pair_da9b, pair_e776, pair_ea53, pair_eabb,
    pair_f592, pair_f726,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct_, piecewise_construct_t};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_b1c91;
use crate::lib::__vector::vector::{
    vector_BigO, vector_ElementOfImplCorpusType, vector_Flag_ptr, vector_WasmCode_ptr, vector_WeakScriptHandle,
    vector_i32, vector_pair_usize_usize,
};
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
use crate::lib::set::set_i32;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::tuple::{
    __Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, __Cr_tuple_39ed7, forward_as_tuple,
    tuple_Isolate_ptr_ref_f986, tuple_ValueNode_ptr_i32,
};
use crate::lib::unordered_map::{
    BranchHintInfo, CallProbabilities, __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator,
    __hash_map_iterator, __unordered_map_equal_00f9, __unordered_map_equal_24bb, __unordered_map_equal_2779,
    __unordered_map_equal_3423, __unordered_map_equal_53b6, __unordered_map_equal_5c4d, __unordered_map_equal_6fa2,
    __unordered_map_equal_8086, __unordered_map_equal_Bytecode_8636, __unordered_map_equal_FeedbackSource_654c,
    __unordered_map_equal_FunctionSig_5abb, __unordered_map_equal_Handle_Module_edde,
    __unordered_map_equal_Handle_String__ee97, __unordered_map_equal_InstanceType_5065,
    __unordered_map_equal_Isolate_ptr_95fe, __unordered_map_equal_JSDispatchHandle_bc35,
    __unordered_map_equal_NativeModule_ptr_8cfd, __unordered_map_equal_OpIndex_6705,
    __unordered_map_equal_RpoNumber_cf4e, __unordered_map_equal_Tagged_Map_a5b8, __unordered_map_equal_ThreadId_f6be,
    __unordered_map_equal_a99a, __unordered_map_equal_c0fd, __unordered_map_equal_ce95, __unordered_map_equal_e3c6,
    __unordered_map_equal_isize_eb22, __unordered_map_equal_pair_i32_i32_ae1e, __unordered_map_equal_pair_i32_i8_6c51,
    __unordered_map_equal_pair_isize_i8_b10c, __unordered_map_equal_u32_011a, __unordered_map_equal_u32_10e4,
    __unordered_map_hasher_1da8, __unordered_map_hasher_25ee, __unordered_map_hasher_6537, __unordered_map_hasher_6f92,
    __unordered_map_hasher_706e, __unordered_map_hasher_BasePage_ptr_0b81, __unordered_map_hasher_Bytecode_f19c,
    __unordered_map_hasher_FeedbackSource_a10a, __unordered_map_hasher_FunctionSig_6a15,
    __unordered_map_hasher_Handle_Module_341d, __unordered_map_hasher_Handle_String__a265,
    __unordered_map_hasher_InstanceType_1afb, __unordered_map_hasher_JSDispatchHandle_3688,
    __unordered_map_hasher_MemoryChunk_ptr_7cc8, __unordered_map_hasher_NativeModule_ptr_26f3,
    __unordered_map_hasher_OpIndex_8a9a, __unordered_map_hasher_RpoNumber_d1d5, __unordered_map_hasher_String16_cf84,
    __unordered_map_hasher_ThreadId_2772, __unordered_map_hasher_a418, __unordered_map_hasher_bce2,
    __unordered_map_hasher_c9dc, __unordered_map_hasher_d07f, __unordered_map_hasher_isize_bd83,
    __unordered_map_hasher_pair_i32_i32_50b4, __unordered_map_hasher_pair_i32_i8_2d76,
    __unordered_map_hasher_pair_isize_i8_45d8, __unordered_map_hasher_u32_8a22, __unordered_map_hasher_u32_d6cc,
    __unordered_map_hasher_usize_0723, unordered_map_0420, unordered_map_08be, unordered_map_31e9, unordered_map_53e1,
    unordered_map_58b8, unordered_map_5a3f, unordered_map_6e0e, unordered_map_8680, unordered_map_8abc,
    unordered_map_9342, unordered_map_9650, unordered_map_9ed4, unordered_map_BasePage_ptr_3855,
    unordered_map_Builtin_CallProbabilities, unordered_map_Builtin_Cluster_ptr, unordered_map_Builtin_u32,
    unordered_map_Bytecode_ba85, unordered_map_FeedbackSource_0edb, unordered_map_FunctionSig_85d3,
    unordered_map_Handle_Module_0548, unordered_map_Handle_String__9318, unordered_map_InstanceType_fa78,
    unordered_map_Isolate_ptr_PerIsolateDebugData, unordered_map_Isolate_ptr_ab09, unordered_map_JSDispatchHandle_u32,
    unordered_map_MemoryChunk_ptr_0661, unordered_map_MutablePage_ptr_55cf, unordered_map_MutablePage_ptr_d661,
    unordered_map_NativeModule_ptr_60a2, unordered_map_NativeModule_ptr_9eca, unordered_map_NativeModule_ptr_b21d,
    unordered_map_NativeModule_ptr_c2ff, unordered_map_Node_ptr_6cb6, unordered_map_Node_ptr_bool_2f43,
    unordered_map_Node_ptr_i32_78a0, unordered_map_OpIndex_17ef, unordered_map_OpIndex_5fec,
    unordered_map_OpIndex_BaseData_1ecf, unordered_map_RpoNumber_8105, unordered_map_Sample_ptr_unique_ptr_Sample,
    unordered_map_Scope_ptr_i32, unordered_map_String16_4913, unordered_map_String16_PropertyPreview_ptr,
    unordered_map_String16_ce82, unordered_map_String16_unique_ptr_Value, unordered_map_String16_unordered_set_i32,
    unordered_map_String16_vector_pair_i32_i32, unordered_map_Tagged_Map_b899, unordered_map_ThreadId_76b7,
    unordered_map_ValueNode_ptr_VirtualObject_ptr, unordered_map_a457, unordered_map_b4e5, unordered_map_b4ef,
    unordered_map_bb03, unordered_map_c5d1, unordered_map_c887, unordered_map_const_DeoptFrame_ptr_i32,
    unordered_map_const_LoadOp_ptr_bb07, unordered_map_const_void_ptr_605c, unordered_map_const_void_ptr_usize,
    unordered_map_const_void_ptr_void_ptr_ptr, unordered_map_dce0, unordered_map_e2e3, unordered_map_fc36,
    unordered_map_i32_8315, unordered_map_i32_8649, unordered_map_i32_Constant_58c4, unordered_map_i32_Global_Value,
    unordered_map_i32_Handle_Object, unordered_map_i32_Handle_ScopeInfo, unordered_map_i32_Node_ptr_6f58,
    unordered_map_i32_ProfileStackTrace, unordered_map_i32_ScriptData, unordered_map_i32_SmallVector_i32_32,
    unordered_map_i32_String16, unordered_map_i32_Tagged_ScopeInfo, unordered_map_i32_V8DebuggerId,
    unordered_map_i32_Variable_3ca3, unordered_map_i32_a4c7, unordered_map_i32_a718, unordered_map_i32_e97c,
    unordered_map_i32_i32, unordered_map_i32_set_Builtin, unordered_map_i32_shared_ptr_WasmWrapperHandle,
    unordered_map_i32_usize, unordered_map_i32_vector_i32, unordered_map_i32_weak_ptr_AsyncStackTrace,
    unordered_map_i32_weak_ptr_V8DebuggerBarrier, unordered_map_isize_Node_ptr_dfcb,
    unordered_map_pair_i32_i32_i32_f161, unordered_map_pair_i32_i8_0fc6, unordered_map_pair_isize_i8_38fc,
    unordered_map_string_InstanceType, unordered_map_string_i32, unordered_map_string_vector_Flag_ptr,
    unordered_map_u32_5c9f, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_State_c79a,
    unordered_map_u32_cdc7, unordered_map_u32_e1a2, unordered_map_u32_u32, unordered_map_u32_usize_ptr,
    unordered_map_u32_vector_u32, unordered_map_usize_Cancelable_ptr, unordered_map_usize_Global_Context,
    unordered_map_usize_u32_ContextHash, unordered_map_usize_unique_ptr_i8_array, unordered_map_usize_usize,
    unordered_map_usize_vector_usize, unordered_map_usize_void_ptr, unordered_map_usize_weak_ptr_AsyncStackTrace,
    unordered_map_void_ptr_c863,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::hashing::{hash, hash_pair_i32_i32, hash_pair_i32_i8, hash_pair_isize_i8};
use crate::src::base::small_vector::SmallVector_i32_32;
use crate::src::base::strong_alias::{StrongAlias, hash_JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::jump_threading::GapJumpRecord_RpoNumberHash;
use crate::src::compiler::escape_analysis::{VariableTracker_State, VirtualObject};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Equal, FeedbackSource_Hash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTarget_Equal, PropertyAccessTarget_Hash};
use crate::src::compiler::node::Node;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{LoadOp, Simd128ReplaceLaneOp, VariableData};
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, turboshaft_SnapshotTableEntry_13633, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, WasmMemoryAddress};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::__utility::swap::swap_hash_NativeModule_ptr;
use crate::src::copies::lib::tuple::forward_as_tuple_15f0;
use crate::src::execution::isolate::{Isolate, Isolate_PerIsolateThreadData, Isolate_ThreadDataTable_Hasher};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_FixedUInt16Array, Handle_equal_to, Handle_hash};
use crate::src::heap::base_page::{BasePage, hash_BasePage_ptr};
use crate::src::heap::marking_worklist::MarkingWorklists_ContextHash;
use crate::src::heap::memory_chunk::{MemoryChunk, hash_MemoryChunk_ptr};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::{
    V8Debugger_CachedStackFrameKey, V8Debugger_CachedStackFrameKey_Equal, V8Debugger_CachedStackFrameKey_Hash,
};
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, ValueNode};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash};
use crate::src::objects::objects::Object_Hasher;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSPrototype, Tagged_Object, internal_Tagged_c3d49};
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNode_Equals, ProfileNode_Hasher};
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
use crate::src::tasks::cancelable_task::Cancelable;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugInfoImpl_PerIsolateDebugData;
use crate::src::wasm::wasm_engine::WasmEngine_IsolateInfo_CodeToLogPerModule;
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_module::FunctionTypeFeedback;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::ZoneAllocator_pair_const_OpIndex_PackNode_ptr;
use crate::src::zone::zone_containers::{ZoneUnorderedSet_InlinedAllocation_ptr, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;

impl __unordered_map_hasher_bce2 {
    #[inline]
    pub unsafe fn op_assign___unordered_map_hasher_bce2_ref(this: *mut Self, p1: *const Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(self, __x: *const tuple_ValueNode_ptr_i32) -> usize {
        hash::<tuple_ValueNode_ptr_i32> { _empty: 0, _of: std::marker::PhantomData }
            .call_tuple_ValueNode_ptr_i32_ref(__x)
    }
}

impl __unordered_map_hasher_String16_cf84 {
    #[inline]
    pub unsafe fn op_assign___unordered_map_hasher_String16_cf84_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        this
    }
}

impl __unordered_map_hasher_u32_8a22 {
    #[inline]
    pub unsafe fn call_pair_const_u32_vector_u32_ref(self, __x: *const pair<u32, vector_BigO>) -> usize {
        __Cr___hash_impl_caa6d::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32((*__x).first)
    }
}

impl __unordered_map_hasher_u32_d6cc {
    #[inline]
    pub unsafe fn call_pair_const_u32_usize_ptr_ref(self, __x: pair<u32, *mut usize>) -> usize {
        __Cr___hash_impl_caa6d::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32(__x.first)
    }
}

impl __unordered_map_hasher_c9dc {
    #[inline]
    pub unsafe fn call_pair_1c35_ref(
        self,
        __x: *const pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
    ) -> usize {
        Object_Hasher { _empty: 0 }.call(Tagged_Object::new_TaggedImpl_1_usize((*__x).first.base))
    }
}

impl __unordered_map_hasher_OpIndex_8a9a {
    #[inline]
    pub unsafe fn call_pair_const_OpIndex_PackNode_ptr_ref(self, __x: pair<OpIndex, *mut PackNode>) -> usize {
        hash::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_OpIndex_ref(__x.first)
    }
}

impl __unordered_map_hasher_isize_bd83 {
    #[inline]
    pub unsafe fn call_isize_ref(self, __x: isize) -> usize {
        hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize_ref(__x)
    }
}

impl __unordered_map_hasher_pair_i32_i8_2d76 {
    #[inline]
    pub unsafe fn call_pair_i32_i8_ref(self, __x: *const pair<i32, i8>) -> usize {
        hash_pair_i32_i8 { _empty: 0, _of: std::marker::PhantomData }.call_pair_i32_i8_ref(__x)
    }
}

impl __unordered_map_hasher_pair_i32_i32_50b4 {
    #[inline]
    pub unsafe fn call_pair_i32_i32_ref(self, __x: *const pair<i32, i32>) -> usize {
        hash_pair_i32_i32 { _empty: 0, _of: std::marker::PhantomData }.call_pair_i32_i32_ref(__x)
    }
}

impl __unordered_map_hasher_pair_isize_i8_45d8 {
    #[inline]
    pub unsafe fn call_pair_isize_i8_ref(self, __x: *const pair<isize, i8>) -> usize {
        hash_pair_isize_i8 { _empty: 0, _of: std::marker::PhantomData }.call_pair_isize_i8_ref(__x)
    }
}

impl __unordered_map_hasher_usize_0723 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_57e7f(self, __x: usize) -> usize {
        MarkingWorklists_ContextHash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_JSDispatchHandle_3688 {
    #[inline]
    pub unsafe fn call_JSDispatchHandle_ref(self, __x: *const StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        hash_JSDispatchHandle { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_ThreadId_2772 {
    #[inline]
    pub unsafe fn call_ThreadId_ref(self, __x: ThreadId) -> usize {
        Isolate_ThreadDataTable_Hasher { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_BasePage_ptr_0b81 {
    #[inline]
    pub unsafe fn call_BasePage_ptr_ref(self, __x: *mut BasePage) -> usize { hash_BasePage_ptr { _empty: 0 }.call(__x) }
}

impl __unordered_map_hasher_1da8 {
    #[inline]
    pub unsafe fn call_CodeEntryAndPosition_ref(self, __x: CodeEntryAndPosition) -> usize {
        ProfileNode_Hasher { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_d07f {
    #[inline]
    pub unsafe fn call_Handle_HeapObject_ref(self, __x: Handle<HeapObject>) -> usize {
        Handle_hash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl __unordered_map_hasher_Handle_Module_341d {
    #[inline]
    pub unsafe fn call_Handle_Module_ref(self, __x: Handle<Module>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::<Module>::internal_new_T_674_f08ef(__x))
    }
}

impl __unordered_map_hasher_Handle_String__a265 {
    #[inline]
    pub unsafe fn call_Handle_String__ref(self, __x: Handle<String_>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::<String_>::internal_new_T_674_f08ef(__x))
    }
}

impl __unordered_map_hasher_InstanceType_1afb {
    #[inline]
    pub unsafe fn call_InstanceType_ref(self, __x: InstanceType) -> usize {
        __Cr___hash_impl_f4add::<InstanceType> { _empty: 0, _of: std::marker::PhantomData }.call_InstanceType(__x)
    }
}

impl __unordered_map_hasher_MemoryChunk_ptr_7cc8 {
    #[inline]
    pub unsafe fn call_MemoryChunk_ptr_ref(self, __x: *mut MemoryChunk) -> usize {
        hash_MemoryChunk_ptr { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_FunctionSig_6a15 {
    #[inline]
    pub unsafe fn call_FunctionSig_ref(self, __x: *const Signature<ValueType>) -> usize {
        hash::<Signature<ValueType>> { _empty: 0, _of: std::marker::PhantomData }.call_FunctionSig_ref(__x)
    }
}

impl __unordered_map_hasher_FeedbackSource_a10a {
    #[inline]
    pub unsafe fn call_FeedbackSource_ref(self, __x: *const FeedbackSource) -> usize {
        FeedbackSource_Hash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_6537 {
    #[inline]
    pub unsafe fn call_PropertyAccessTarget_ref(self, __x: *const PropertyAccessTarget) -> usize {
        PropertyAccessTarget_Hash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_RpoNumber_d1d5 {
    #[inline]
    pub unsafe fn call_RpoNumber_ref(self, __x: RpoNumber) -> usize {
        GapJumpRecord_RpoNumberHash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_25ee {
    #[inline]
    pub unsafe fn call_WasmMemoryAddress_ref(self, __x: *const WasmMemoryAddress) -> usize {
        hash::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }.call_WasmMemoryAddress_ref(__x)
    }
}

impl __unordered_map_hasher_Bytecode_f19c {
    #[inline]
    pub unsafe fn call_Bytecode_ref(self, __x: Bytecode) -> usize {
        __Cr___hash_impl_f4add::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call_Bytecode(__x)
    }
}

impl __unordered_map_hasher_6f92 {
    #[inline]
    pub unsafe fn call_ImportWrapperCacheKey_ref(self, __x: *const ImportWrapperCacheKey) -> usize {
        ImportWrapperCacheKey_Hash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_706e {
    #[inline]
    pub unsafe fn call_StackEntryWrapperCacheKey_ref(self, __x: *const StackEntryWrapperCacheKey) -> usize {
        StackEntryWrapperCacheKey_Hash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_a418 {
    #[inline]
    pub unsafe fn call_CachedStackFrameKey_ref(self, __x: V8Debugger_CachedStackFrameKey) -> usize {
        V8Debugger_CachedStackFrameKey_Hash { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_hasher_NativeModule_ptr_26f3 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_hash_NativeModule_ptr(
            this as *mut __Cr_hash_1c9ed<*mut NativeModule>,
            __y as *mut __Cr_hash_1c9ed<*mut NativeModule>,
        );
    }
}

#[inline]
pub unsafe fn swap_NativeModule_ptr_cb1e(
    __x: *mut __unordered_map_hasher_NativeModule_ptr_26f3,
    __y: *mut __unordered_map_hasher_NativeModule_ptr_26f3,
) {
    __unordered_map_hasher_NativeModule_ptr_26f3::swap(__x, __y);
}

impl __unordered_map_equal_3423 {
    #[inline]
    pub unsafe fn call_pair_c9b4_ref(
        self,
        __x: pair<*const WasmCode, unique_ptr_DebugSideTable>,
        __y: pair<*const WasmCode, unique_ptr_DebugSideTable>,
    ) -> bool {
        __Cr_equal_to_7c429::<*const WasmCode> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d(__x.first, __y.first)
    }
}

impl __unordered_map_equal_u32_011a {
    #[inline]
    pub unsafe fn call_pair_const_u32_vector_u32_ref(
        self,
        __x: *const pair<u32, vector_BigO>,
        __y: *const pair<u32, vector_BigO>,
    ) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7((*__x).first, (*__y).first)
    }
}

impl __unordered_map_equal_u32_10e4 {
    #[inline]
    pub unsafe fn call_pair_const_u32_usize_ptr_ref(
        self,
        __x: pair<u32, *mut usize>,
        __y: pair<u32, *mut usize>,
    ) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(__x.first, __y.first)
    }
}

impl __unordered_map_equal_Isolate_ptr_95fe {
    #[inline]
    pub unsafe fn call_pair_58c7_ref(
        self,
        __x: pair<*mut Isolate, *mut CpuProfiler>,
        __y: pair<*mut Isolate, *mut CpuProfiler>,
    ) -> bool {
        __Cr_equal_to_7c429::<*mut Isolate> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_5f213(__x.first, __y.first)
    }
}

impl __unordered_map_equal_6fa2 {
    #[inline]
    pub unsafe fn call_pair_1c35_ref_pair_1c35_ref_const(
        self,
        __x: *const pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __y: *const pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
    ) -> bool {
        __Cr_equal_to_7c429::<Tagged_HeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call_Tagged_HeapObject_ref((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_pair_1c35_ref_Tagged_HeapObject_ref_const(
        self,
        __x: *const pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __y: Tagged_HeapObject,
    ) -> bool {
        __Cr_equal_to_7c429::<Tagged_HeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call_Tagged_HeapObject_ref((*__x).first, __y)
    }
}

impl __unordered_map_equal_OpIndex_6705 {
    #[inline]
    pub unsafe fn call_pair_const_OpIndex_PackNode_ptr_ref(
        self,
        __x: pair<OpIndex, *mut PackNode>,
        __y: pair<OpIndex, *mut PackNode>,
    ) -> bool {
        __Cr_equal_to_7c429::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }
            .call_OpIndex_ref(__x.first, __y.first)
    }
}

impl __unordered_map_equal_isize_eb22 {
    #[inline]
    pub unsafe fn call_pair_const_isize_Node_ptr_ref(self, __x: pair<isize, *mut Node>, __y: isize) -> bool {
        __Cr_equal_to_7c429::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_i32_i8_6c51 {
    #[inline]
    pub unsafe fn call_pair_const_pair_i32_i8_Node_ptr_ref(
        self,
        __x: pair_const_pair_i32_i8_Node_ptr,
        __y: pair<i32, i8>,
    ) -> bool {
        equal_to_pair_i32_i8 { _empty: 0, _of: std::marker::PhantomData }.call_pair_i32_i8_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_i32_i32_ae1e {
    #[inline]
    pub unsafe fn call_pair_const_pair_i32_i32_i32_ref(
        self,
        __x: pair_const_pair_i32_i32_i32,
        __y: pair<i32, i32>,
    ) -> bool {
        equal_to_pair_i32_i32 { _empty: 0, _of: std::marker::PhantomData }.call_pair_i32_i32_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_isize_i8_b10c {
    #[inline]
    pub unsafe fn call_pair_const_pair_isize_i8_Node_ptr_ref(
        self,
        __x: *const pair_const_pair_isize_i8_Node_ptr,
        __y: pair<isize, i8>,
    ) -> bool {
        equal_to_pair_isize_i8 { _empty: 0, _of: std::marker::PhantomData }.call_pair_isize_i8_ref((*__x).first, __y)
    }
}

impl __unordered_map_equal_00f9 {
    #[inline]
    pub unsafe fn call_pair_f7aa_ref(
        self,
        __x: *const pair<tuple_ValueNode_ptr_i32, *mut crate::src::maglev::maglev_ir::Node>,
        __y: *const tuple_ValueNode_ptr_i32,
    ) -> bool {
        __Cr_equal_to_7c429::<tuple_ValueNode_ptr_i32> { _empty: 0, _of: std::marker::PhantomData }
            .call_tuple_ValueNode_ptr_i32_ref(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_JSDispatchHandle_bc35 {
    #[inline]
    pub unsafe fn call_pair_const_JSDispatchHandle_u32_ref(
        self,
        __x: pair_const_JSDispatchHandle_u32,
        __y: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> bool {
        equal_to_JSDispatchHandle { _empty: 0, _of: std::marker::PhantomData }.call_JSDispatchHandle_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_ThreadId_f6be {
    #[inline]
    pub unsafe fn call_pair_const_ThreadId_3104_ref(
        self,
        __x: pair<ThreadId, *mut Isolate_PerIsolateThreadData>,
        __y: ThreadId,
    ) -> bool {
        __Cr_equal_to_7c429::<ThreadId> { _empty: 0, _of: std::marker::PhantomData }.call_ThreadId_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_c0fd {
    #[inline]
    pub unsafe fn call_pair_f37d_ref(
        self,
        __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>,
        __y: CodeEntryAndPosition,
    ) -> bool {
        ProfileNode_Equals { _empty: 0 }.call((*__x).first, __y)
    }
}

impl __unordered_map_equal_ce95 {
    #[inline]
    pub unsafe fn call_pair_const_Handle_HeapObject_usize_ref(
        self,
        __x: pair_const_Handle_HeapObject_usize,
        __y: Handle<HeapObject>,
    ) -> bool {
        Handle_equal_to::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl __unordered_map_equal_Handle_Module_edde {
    #[inline]
    pub unsafe fn call_pair_0776_ref(self, __x: pair_0776, __y: Handle<Module>) -> bool {
        ModuleHandleEqual { _empty: 0 }.call(
            DirectHandle::<Module>::internal_new_T_674_f08ef(__x.first),
            DirectHandle::<Module>::internal_new_T_674_f08ef(__y),
        )
    }
}

impl __unordered_map_equal_Handle_String__ee97 {
    #[inline]
    pub unsafe fn call_pair_1640_ref(self, __x: pair_1640, __y: Handle<String_>) -> bool {
        StringHandleEqual { _empty: 0 }.call(
            DirectHandle::<String_>::internal_new_T_674_f08ef(__x.first),
            DirectHandle::<String_>::internal_new_T_674_f08ef(__y),
        )
    }
}

impl __unordered_map_equal_InstanceType_5065 {
    #[inline]
    pub unsafe fn call_pair_b3e6_ref(
        self,
        __x: *const pair<InstanceType, unordered_map_string_i32>,
        __y: InstanceType,
    ) -> bool {
        __Cr_equal_to_7c429::<u16> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_638f9((*__x).first, __y)
    }
}

impl __unordered_map_equal_FunctionSig_5abb {
    #[inline]
    pub unsafe fn call_pair_82de_ref(self, __x: *const pair_82de, __y: *const Signature<ValueType>) -> bool {
        __Cr_equal_to_7c429::<Signature<ValueType>> { _empty: 0, _of: std::marker::PhantomData }
            .call_FunctionSig_ref(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_8086 {
    #[inline]
    pub unsafe fn call_pair_0cf4_ref(
        self,
        __x: *const pair_0cf4,
        __y: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    ) -> bool {
        __Cr_equal_to_7c429::<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
        .__Cr_call_T_T_const_f55d7((*__x).first, __y)
    }
}

impl __unordered_map_equal_a99a {
    #[inline]
    pub unsafe fn call_pair_b12d_ref(self, __x: pair_b12d, __y: Tagged_HeapObject) -> bool {
        __Cr_equal_to_7c429::<Tagged_HeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call_Tagged_HeapObject_ref(__x.first, __y)
    }
}

impl __unordered_map_equal_Tagged_Map_a5b8 {
    #[inline]
    pub unsafe fn call_pair_const_Tagged_Map_7408_ref(
        self,
        __x: pair_const_Tagged_Map_7408,
        __y: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> bool {
        __Cr_equal_to_7c429::<internal_Tagged_c3d49<Map, Tagged_HeapObject>> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
        .__Cr_call_T_T_const_f55d7(__x.first, __y)
    }
}

impl __unordered_map_equal_FeedbackSource_654c {
    #[inline]
    pub unsafe fn call_pair_cfb2_ref(
        self,
        __x: *const pair<FeedbackSource, *const ProcessedFeedback>,
        __y: FeedbackSource,
    ) -> bool {
        FeedbackSource_Equal { _empty: 0 }.call((*__x).first, __y)
    }
}

impl __unordered_map_equal_5c4d {
    #[inline]
    pub unsafe fn call_pair_454e_ref(
        self,
        __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
        __y: *const PropertyAccessTarget,
    ) -> bool {
        PropertyAccessTarget_Equal { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_RpoNumber_cf4e {
    #[inline]
    pub unsafe fn call_pair_const_RpoNumber_2ac4_ref(
        self,
        __x: *const pair_const_RpoNumber_2ac4,
        __y: RpoNumber,
    ) -> bool {
        __Cr_equal_to_7c429::<RpoNumber> { _empty: 0, _of: std::marker::PhantomData }
            .call_RpoNumber_ref((*__x).first, __y)
    }
}

impl __unordered_map_equal_53b6 {
    #[inline]
    pub unsafe fn call_pair_df50_ref(
        self,
        __x: *const pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>,
        __y: WasmMemoryAddress,
    ) -> bool {
        __Cr_equal_to_7c429::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }
            .call_WasmMemoryAddress_ref((*__x).first, __y)
    }
}

impl __unordered_map_equal_Bytecode_8636 {
    #[inline]
    pub unsafe fn call_pair_const_Bytecode_0f59_ref(
        self,
        __x: pair<Bytecode, unique_ptr_BytecodeSequenceNode>,
        __y: Bytecode,
    ) -> bool {
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_T_T_const_d76db(__x.first, __y)
    }
}

impl __unordered_map_equal_24bb {
    #[inline]
    pub unsafe fn call_pair_9265_ref(self, __x: *const pair_9265, __y: *const ImportWrapperCacheKey) -> bool {
        __Cr_equal_to_7c429::<ImportWrapperCacheKey> { _empty: 0, _of: std::marker::PhantomData }
            .call_ImportWrapperCacheKey_ref(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_2779 {
    #[inline]
    pub unsafe fn call_pair_90cb_ref(self, __x: *const pair_90cb, __y: StackEntryWrapperCacheKey) -> bool {
        __Cr_equal_to_7c429::<StackEntryWrapperCacheKey> { _empty: 0, _of: std::marker::PhantomData }
            .call_StackEntryWrapperCacheKey_ref((*__x).first, __y)
    }
}

impl __unordered_map_equal_e3c6 {
    #[inline]
    pub unsafe fn call_pair_d8d8_ref(self, __x: *const pair_d8d8, __y: V8Debugger_CachedStackFrameKey) -> bool {
        V8Debugger_CachedStackFrameKey_Equal { _empty: 0 }.call((*__x).first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_8cfd {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        __Cr_swap_T_T_41_b1c91::<*mut NativeModule>(
            this as *mut __Cr_equal_to_7c429<*mut NativeModule>,
            __y as *mut __Cr_equal_to_7c429<*mut NativeModule>,
        );
    }
}

#[inline]
pub unsafe fn swap_NativeModule_ptr_70c8(
    __x: *mut __unordered_map_equal_NativeModule_ptr_8cfd,
    __y: *mut __unordered_map_equal_NativeModule_ptr_8cfd,
) {
    __unordered_map_equal_NativeModule_ptr_8cfd::swap(__x, __y);
}

impl __hash_map_const_iterator<__hash_const_iterator_8b50> {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl rt::Destroy for unordered_map_i32_set_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_set_Builtin) { unordered_map_i32_set_Builtin::__Cr_dtor_7de09(this) }
}

impl rt::Destroy for unordered_map_i32_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_vector_i32) { unordered_map_i32_vector_i32::__Cr_dtor_9c003(this) }
}

impl rt::Destroy for unordered_map_i32_ProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_ProfileStackTrace) {
        unordered_map_i32_ProfileStackTrace::__Cr_dtor_9c003(this)
    }
}

impl rt::Destroy for unordered_map_i32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_usize) { unordered_map_i32_usize::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for unordered_map_i32_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Handle_Object) {
        unordered_map_i32_Handle_Object::__Cr_dtor_0fbf7(this)
    }
}

impl rt::Destroy for unordered_map_i32_Handle_ScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Handle_ScopeInfo) {
        unordered_map_i32_Handle_ScopeInfo::__Cr_dtor_0fbf7(this)
    }
}

impl rt::Destroy for unordered_map_i32_Tagged_ScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Tagged_ScopeInfo) {
        unordered_map_i32_Tagged_ScopeInfo::__Cr_dtor_0fbf7(this)
    }
}

impl rt::Destroy for unordered_map_string_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_i32) { unordered_map_string_i32::__Cr_dtor_6a15f(this) }
}

impl rt::Destroy for BranchHintInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintInfo) { BranchHintInfo::__Cr_dtor_c03a3(this) }
}

impl rt::Destroy for unordered_map_usize_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_void_ptr) { unordered_map_usize_void_ptr::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for CallProbabilities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProbabilities) { CallProbabilities::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for unordered_map_Scope_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_Scope_ptr_i32) { unordered_map_Scope_ptr_i32::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for unordered_map_b4e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_b4e5) { unordered_map_b4e5::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_ValueNode_ptr_VirtualObject_ptr) {
        unordered_map_ValueNode_ptr_VirtualObject_ptr::__Cr_dtor_0fbf7(this)
    }
}

impl rt::Destroy for unordered_map_NativeModule_ptr_60a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_NativeModule_ptr_60a2) {
        unordered_map_NativeModule_ptr_60a2::__Cr_dtor_9c003(this)
    }
}

impl rt::Destroy for unordered_map_NativeModule_ptr_b21d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_NativeModule_ptr_b21d) {
        unordered_map_NativeModule_ptr_b21d::__Cr_dtor_72c22(this)
    }
}

impl rt::Destroy for unordered_map_String16_vector_pair_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_String16_vector_pair_i32_i32) {
        unordered_map_String16_vector_pair_i32_i32::__Cr_dtor_d7ded(this)
    }
}

impl rt::Destroy for unordered_map_String16_PropertyPreview_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_String16_PropertyPreview_ptr) {
        unordered_map_String16_PropertyPreview_ptr::__Cr_dtor_43063(this)
    }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn __Cr_ctor_unordered_map_c5d1_ref_533b7(this: *mut Self, __u: *const Self) {
        __hash_table_a41f::__Cr_ctor___hash_table_a41f_ref_818f1(&raw mut (*this).__table_, &raw const (*__u).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_unordered_map_c5d1_ref_68049(this: *mut Self, __u: *mut Self) {
        __hash_table_a41f::__Cr_ctor___hash_table_a41f_ref_9f043(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_a41f::op_assign(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn find_tuple_ValueNode_ptr_i32_ref(
        this: *mut Self,
        __k: *const tuple_ValueNode_ptr_i32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_4a64>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_4a64>>::new_T(
            __hash_table_a41f::find_tuple_ValueNode_ptr_i32(&raw mut (*this).__table_, __k),
        )
    }

    pub unsafe fn op_index_tuple_ValueNode_ptr_i32_ref(
        this: *mut Self,
        __k: *const tuple_ValueNode_ptr_i32,
    ) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        &raw mut (*__hash_table_a41f::__emplace_unique_bb1e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const tuple_ValueNode_ptr_i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn __Cr_dtor_fb24f(this: *mut Self) { __hash_table_1052::__Cr_dtor_7f78b(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_WasmCode_ptr_ref_0c65(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr_DebugSideTable,
    ) -> pair_46cf {
        pair_46cf::__Cr_new_T_185_9f4a5(__hash_table_1052::__emplace_unique_WasmCode_ptr_ref_6eca(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase_WasmCode_ptr_ref(this: *mut Self, __k: *const *const WasmCode) -> usize {
        __hash_table_1052::__erase_unique_const_WasmCode_ptr(&raw mut (*this).__table_, __k)
    }

    pub unsafe fn op_index_WasmCode_ptr_ref(
        this: *mut Self,
        __k: *const *const WasmCode,
    ) -> *mut unique_ptr_DebugSideTable {
        &raw mut (*__hash_table_1052::__emplace_unique_c2b4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const WasmCode>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_dce0 {
    #[inline]
    pub unsafe fn __Cr_dtor_89442(this: *mut Self) { __hash_table_2a24::__Cr_dtor_42c3c(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_WasmCode_ptr_ref_UniqueArray_u8(
        this: *mut Self,
        __args: *mut *const WasmCode,
        __args_2: *mut UniqueArray<u8, *mut u8>,
    ) -> pair_eabb {
        pair_eabb::__Cr_new_T_185_9f4a5(__hash_table_2a24::__emplace_unique_WasmCode_ptr_ref_UniqueArray_u8(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_6e0e {
    #[inline]
    pub unsafe fn __Cr_dtor_14c1e(this: *mut Self) { __hash_table_4ac0::__Cr_dtor_0c518(&raw mut (*this).__table_); }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn __Cr_dtor_8c7fb(this: *mut Self) { __hash_table_9b5e::__Cr_dtor_1bd87(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_i32_ref_f5630(
        this: *mut Self,
        __k: *const i32,
    ) -> *mut map_i32_V8InspectorSessionImpl_ptr {
        &raw mut (*__hash_table_9b5e::__emplace_unique_76b1(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_i32_ref_c22ff(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut map_i32_V8InspectorSessionImpl_ptr {
        &raw mut (*__hash_table_9b5e::__emplace_unique_a5b5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn __Cr_dtor_7de09(this: *mut Self) { __hash_table_bec4::__Cr_dtor_880fe(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_i32_ref_set_Builtin(this: *mut Self, __args: *mut i32, __args_2: *mut set_i32) -> pair_0a11 {
        pair_0a11::__Cr_new_T_185_9f4a5(__hash_table_bec4::__emplace_unique_i32_ref_set_Builtin(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __hash_table_bec4::__Cr___count_unique_i32_i32_ref_const_1999_d170d(&raw const (*this).__table_, __k)
    }

    pub unsafe fn at(this: *mut Self, __k: *const i32) -> *mut set_i32 {
        let i = Self::__Cr_find_i32_ref_9cb8f(this, __k);
        if __Cr_op_eq_T_T_95895::<i32, set_i32>(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }

    pub unsafe fn at_const(this: *const Self, __k: *const i32) -> *const set_i32 {
        let i = Self::__Cr_find_i32_ref_const_38bc7(this, __k);
        if __Cr_op_eq_T_T_7a4cb::<i32, set_i32>(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn __Cr_dtor_83041(this: *mut Self) { __hash_table_0ff6::__Cr_dtor_aebbd(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_i32_ref_6cc0e(this: *mut Self, __k: *const i32) -> *mut unique_ptr_b4f2 {
        &raw mut (*__hash_table_0ff6::__emplace_unique_2958(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn __Cr_dtor_fa0f6(this: *mut Self) { __hash_table_aa70::__Cr_dtor_24d75(&raw mut (*this).__table_); }
}

impl unordered_map_i32_SmallVector_i32_32 {
    #[inline]
    pub unsafe fn __Cr_dtor_6fe22(this: *mut Self) { __hash_table_ff4b::__Cr_dtor_f2153(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_i32_ref_SmallVector_i32_32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut SmallVector_i32_32,
    ) -> pair_2f1f {
        pair_2f1f::__Cr_new_T_185_9f4a5(__hash_table_ff4b::__emplace_unique_i32_ref_SmallVector_i32_32(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_i32_ref_51406(this: *mut Self, __k: *const i32) -> *mut SmallVector_i32_32 {
        &raw mut (*__hash_table_ff4b::__emplace_unique_7993(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn __Cr_dtor_d5e3f(this: *mut Self) { __hash_table_b5ba::__Cr_dtor_b4bcc(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn try_emplace_ca54(
        this: *mut Self,
        __k: *mut i32,
        __args: *mut internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut AllocationTracker,
        __args_5: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> pair_d0f6 {
        pair_d0f6::__Cr_new_T_185_9f4a5(__hash_table_b5ba::__emplace_unique_a408(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple_15f0(__args, __args_3, __args_4, __args_5),
        ))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d598(this: *mut Self) { __hash_table_efee::__Cr_dtor_cac95(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_clear_f82f1(this: *mut Self) { __hash_table_efee::__Cr_clear_09cd8(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_i32_ref_5b452(this: *mut Self, __k: *const i32) -> *mut String16 {
        &raw mut (*__hash_table_efee::__emplace_unique_0941(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_vector_Flag_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_a5903(this: *mut Self) { __hash_table_101e::__Cr_dtor_5109c(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn erase_string_ref(this: *mut Self, __k: *const string) -> usize {
        __hash_table_101e::__Cr___erase_unique_string_string_ref_1941_62609(&raw mut (*this).__table_, __k)
    }

    pub unsafe fn __Cr_op_index_string_ref_38866(this: *mut Self, __k: *mut string) -> *mut vector_Flag_ptr {
        &raw mut (*__hash_table_101e::__emplace_unique_ea0f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut string>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_c03a3(this: *mut Self) { __hash_table_44bf::__Cr_dtor_09298(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_44bf::op_assign___hash_table_44bf_ref(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_BranchHintMap(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut BranchHintMap,
    ) -> pair_9e1e {
        pair_9e1e::__Cr_new_T_185_9f4a5(__hash_table_44bf::__emplace_unique_u32_ref_BranchHintMap(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn __Cr_dtor_5527b(this: *mut Self) { __hash_table_12b4::__Cr_dtor_39b74(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_u32_ref_FunctionTypeFeedback(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut FunctionTypeFeedback,
    ) -> pair_54ef {
        pair_54ef::__Cr_new_T_185_9f4a5(__hash_table_12b4::__emplace_unique_u32_ref_FunctionTypeFeedback(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_u32_ref_b6466(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_d494>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_d494>>::new_T(__hash_table_12b4::find_u32(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_u32_ref_d1f87(this: *mut Self, __k: *const u32) -> *mut FunctionTypeFeedback {
        &raw mut (*__hash_table_12b4::__emplace_unique_1737(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_u32_ref_776f5(this: *mut Self, __k: *mut u32) -> *mut FunctionTypeFeedback {
        &raw mut (*__hash_table_12b4::__emplace_unique_9390(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn __Cr_dtor_2bb8b(this: *mut Self) { __hash_table_94d4::__Cr_dtor_3f026(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_BasePage_ptr_ref_52cd(
        this: *mut Self,
        __args: *mut *mut BasePage,
        __args_2: *mut unique_ptr_4834,
    ) -> pair_e776 {
        pair_e776::__Cr_new_T_185_9f4a5(__hash_table_94d4::__emplace_unique_BasePage_ptr_ref_8fee(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_BasePage_ptr_ref(
        this: *mut Self,
        __k: *const *mut BasePage,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_7c4a>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_7c4a>>::new_T(__hash_table_94d4::find_BasePage_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn __Cr_dtor_fdb5f(this: *mut Self) { __hash_table_1e0f::__Cr_dtor_d802f(&raw mut (*this).__table_); }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn __Cr_dtor_d23c9(this: *mut Self) { __hash_table_a850::__Cr_dtor_1c6d8(&raw mut (*this).__table_); }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn __Cr_dtor_373e5(this: *mut Self) { __hash_table_b4cd::__Cr_dtor_b4dd5(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_37f5f(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut DebugInfoImpl_PerIsolateDebugData {
        &raw mut (*__hash_table_b4cd::__emplace_unique_a951(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_82da0(
        this: *mut Self,
        __k: *mut *mut Isolate,
    ) -> *mut DebugInfoImpl_PerIsolateDebugData {
        &raw mut (*__hash_table_b4cd::__emplace_unique_106c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut Isolate>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn __Cr_dtor_8190d(this: *mut Self) { __hash_table_6725::__Cr_dtor_a1658(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_clear_e79dc(this: *mut Self) { __hash_table_6725::__Cr_clear_6caaa(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_MutablePage_ptr_ref_0279c(
        this: *mut Self,
        __k: *const *mut MutablePage,
    ) -> *mut unique_ptr_TypedSlots {
        &raw mut (*__hash_table_6725::__emplace_unique_697a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut MutablePage>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn __Cr_dtor_343bc(this: *mut Self) { __hash_table_acd9::__Cr_dtor_ac9c5(&raw mut (*this).__table_); }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn __Cr_dtor_63646(this: *mut Self) { __hash_table_070f::__Cr_dtor_fe883(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn insert_pair_0cf4_ref(this: *mut Self, __x: *mut pair_0cf4) -> pair_4701 {
        pair_4701::__Cr_new_T_185_9f4a5(__hash_table_070f::__emplace_unique_ae7c(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn emplace_4364(
        this: *mut Self,
        __args: *mut internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        __args_2: *mut flat_hash_set_i32_Hash_i32_e113,
    ) -> pair_4701 {
        pair_4701::__Cr_new_T_185_9f4a5(__hash_table_070f::__emplace_unique_6ca3(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_0eba2(this: *mut Self) { __hash_table_070f::__Cr_clear_f85f9(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn find_Tagged_EphemeronHashTable_ref(
        this: *mut Self,
        __k: *const internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    ) -> __hash_map_iterator<__hash_iterator_7535> {
        __hash_map_iterator::<__hash_iterator_7535>::new_T(__hash_table_070f::find_Tagged_EphemeronHashTable(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn __Cr_dtor_da1fb(this: *mut Self) { __hash_table_03b1::__Cr_dtor_12614(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn find_Bytecode_ref(
        this: *mut Self,
        __k: *const Bytecode,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_057e>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_057e>>::new_T(__hash_table_03b1::find_Bytecode(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_Bytecode_ref_const(
        this: *const Self,
        __k: *const Bytecode,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_057e>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_057e>>::__Cr_new_T_92fa9(
            __hash_table_03b1::find_Bytecode_const(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn op_index_Bytecode_ref(this: *mut Self, __k: *const Bytecode) -> *mut unique_ptr_BytecodeSequenceNode {
        &raw mut (*__hash_table_03b1::__emplace_unique_1a51(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Bytecode>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn __Cr_dtor_05d4a(this: *mut Self) { __hash_table_5f4a::__Cr_dtor_30632(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn __Cr_dtor_40286(this: *mut Self) { __hash_table_c6ac::__Cr_dtor_91178(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn insert_fbb3(
        this: *mut Self,
        __x: *mut pair<*mut NativeModule, unique_ptr_NativeModuleInfo>,
    ) -> pair_8dfa {
        pair_8dfa::__Cr_new_T_185_9f4a5(__hash_table_c6ac::__emplace_unique_b30a(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn __Cr_dtor_5dfe5(this: *mut Self) { __hash_table_1e69::__Cr_dtor_0f50e(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_b49be(
        this: *mut Self,
        __k: *mut *mut NativeModule,
    ) -> *mut vector_WeakScriptHandle {
        &raw mut (*__hash_table_1e69::__emplace_unique_cfc7(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut NativeModule>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn __Cr_dtor_72c22(this: *mut Self) { __hash_table_8b75::__Cr_dtor_851ca(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_clear_77de3(this: *mut Self) { __hash_table_8b75::__Cr_clear_51f1b(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        __hash_table_8b75::swap___hash_table_8b75_ref(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }

    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_395a6(
        this: *mut Self,
        __k: *const *mut NativeModule,
    ) -> *mut WasmEngine_IsolateInfo_CodeToLogPerModule {
        &raw mut (*__hash_table_8b75::__emplace_unique_1b88(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut NativeModule>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_7fea4(
        this: *mut Self,
        __k: *mut *mut NativeModule,
    ) -> *mut WasmEngine_IsolateInfo_CodeToLogPerModule {
        &raw mut (*__hash_table_8b75::__emplace_unique_f1f5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut NativeModule>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn __Cr_dtor_402b3(this: *mut Self) { __hash_table_64e0::__Cr_dtor_0096a(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_clear_815c3(this: *mut Self) { __hash_table_64e0::__Cr_clear_6f761(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_String16_ref_e2d8a(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut shared_ptr<V8DebuggerScript, *mut V8DebuggerScript> {
        &raw mut (*__hash_table_64e0::__emplace_unique_0ace(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn at_String16_ref(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut shared_ptr<V8DebuggerScript, *mut V8DebuggerScript> {
        let i = Self::find_String16_ref(this, __k);
        if __Cr_op_eq_T_T_95895::<String16, shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>>(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn __Cr_dtor_bf00e(this: *mut Self) { __hash_table_011e::__Cr_dtor_117a1(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_clear_caded(this: *mut Self) { __hash_table_011e::__Cr_clear_b521b(&raw mut (*this).__table_); }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_1493f(this: *mut Self) { __hash_table_4568::__Cr_dtor_8f0bf(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn find_String16_ref_const(
        this: *const Self,
        __k: *const String16,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_f2e5>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_f2e5>>::__Cr_new_T_92fa9(
            __hash_table_4568::find_String16_ref_const_1813(&raw const (*this).__table_, __k),
        )
    }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_8e532(this: *mut Self) { __hash_table_377b::__Cr_dtor_31f57(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn count_String16_ref(this: *const Self, __k: *const String16) -> usize {
        __hash_table_377b::__Cr___count_unique_String16_String16_ref_const_1999_c5ad9(&raw const (*this).__table_, __k)
    }

    pub unsafe fn __Cr_op_index_String16_ref_10fbe(this: *mut Self, __k: *const String16) -> *mut unordered_set_i32 {
        &raw mut (*__hash_table_377b::__emplace_unique_3578(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_43063(this: *mut Self) { __hash_table_36f8::__Cr_dtor_d6797(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_String16_ref_567cd(this: *mut Self, __k: *const String16) -> *mut *mut PropertyPreview {
        &raw mut (*__hash_table_36f8::__emplace_unique_64d2(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_String16_ref_2329e(this: *mut Self, __k: *mut String16) -> *mut *mut PropertyPreview {
        &raw mut (*__hash_table_36f8::__emplace_unique_8b07(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn op_assign_unordered_map_i32_shared_ptr_WasmWrapperHandle_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        __hash_table_88c8::op_assign___hash_table_88c8_ref(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_c3aa(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) -> pair_56cd {
        pair_56cd::__Cr_new_T_185_9f4a5(__hash_table_88c8::__emplace_unique_i32_ref_6937(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn op_assign_unordered_map_i32_ProfileStackTrace_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_11ef::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn op_assign_unordered_map_String16_vector_pair_i32_i32_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        __hash_table_3f4f::op_assign___hash_table_3f4f_ref(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
        ZoneAllocator_pair_const_OpIndex_PackNode_ptr::new_T::<__hash_node_604b>(
            *__hash_table_fd5f::__node_alloc_const(&raw const (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn merge_hash_OpIndex_equal_to_OpIndex(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).op_eq(Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __hash_table_fd5f::__node_handle_merge_unique_5aa3(&raw mut (*this).__table_, &raw mut (*__source).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_find_OpIndex_ref_7ffb6(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_604b>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_604b>>::new_T(__hash_table_fd5f::find_OpIndex(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_OpIndex_ref_55b9a(this: *mut Self, __k: *const OpIndex) -> *mut *mut PackNode {
        &raw mut (*__hash_table_fd5f::__emplace_unique_f5af(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn insert_pair_const_void_ptr_c98d_ref(
        this: *mut Self,
        __x: *mut pair_const_void_ptr_c98d,
    ) -> pair_b4d4 {
        pair_b4d4::__Cr_new_T_185_9f4a5(__hash_table_95f8::__emplace_unique_345b(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_const_void_ptr_usize_ref(
        this: *mut Self,
        __x: *mut pair<*const rt::c_void, usize>,
    ) -> pair_2c12 {
        pair_2c12::__Cr_new_T_185_9f4a5(__hash_table_d6d7::__emplace_unique_pair_const_void_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_i32_a4c7 {
    #[inline]
    pub unsafe fn insert_pair_const_i32_71f1_ref(this: *mut Self, __x: *mut pair_const_i32_71f1) -> pair_694a {
        pair_694a::__Cr_new_T_185_9f4a5(__hash_table_7a35::__emplace_unique_3957(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_ref_c280b(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<__hash_iterator_b9d3> {
        __hash_map_iterator::<__hash_iterator_b9d3>::new_T(__hash_table_7a35::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Handle_Module_0548 {
    #[inline]
    pub unsafe fn insert_pair_0776_ref(this: *mut Self, __x: *mut pair_0776) -> pair_c835 {
        pair_c835::__Cr_new_T_185_9f4a5(__hash_table_e190::__emplace_unique_6a23(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn insert_pair_b12d_ref(this: *mut Self, __x: *mut pair_b12d) -> pair_d901 {
        pair_d901::__Cr_new_T_185_9f4a5(__hash_table_6326::__emplace_unique_903f(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn insert_pair_cfb2_ref(
        this: *mut Self,
        __x: *mut pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> pair_1db8 {
        pair_1db8::__Cr_new_T_185_9f4a5(__hash_table_789d::__emplace_unique_e79d(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_FeedbackSource_ref(
        this: *const Self,
        __k: *const FeedbackSource,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_1ab5>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_1ab5>>::__Cr_new_T_92fa9(
            __hash_table_789d::find_FeedbackSource(&raw const (*this).__table_, __k),
        )
    }
}

impl unordered_map_e2e3 {
    #[inline]
    pub unsafe fn insert_pair_454e_ref(
        this: *mut Self,
        __x: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> pair_90a3 {
        pair_90a3::__Cr_new_T_185_9f4a5(__hash_table_4784::__emplace_unique_3420(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_PropertyAccessTarget_ref(
        this: *mut Self,
        __k: *const PropertyAccessTarget,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_f869>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_f869>>::new_T(
            __hash_table_4784::find_PropertyAccessTarget(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_map_RpoNumber_8105 {
    #[inline]
    pub unsafe fn insert_pair_const_RpoNumber_2ac4_ref(
        this: *mut Self,
        __x: *mut pair_const_RpoNumber_2ac4,
    ) -> pair_159c {
        pair_159c::__Cr_new_T_185_9f4a5(__hash_table_5e05::__emplace_unique_78c3(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_RpoNumber_ref(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> __hash_map_iterator<__hash_iterator_2436> {
        __hash_map_iterator::<__hash_iterator_2436>::new_T(__hash_table_5e05::find_RpoNumber(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn insert_pair_const_OpIndex_BaseData_ref(
        this: *mut Self,
        __x: *mut pair<OpIndex, BaseData>,
    ) -> pair_6185 {
        pair_6185::__Cr_new_T_185_9f4a5(__hash_table_212d::__emplace_unique_pair_const_OpIndex_BaseData(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_58b8 {
    #[inline]
    pub unsafe fn insert_pair_df50_ref(
        this: *mut Self,
        __x: *mut pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>,
    ) -> pair_5c6c {
        pair_5c6c::__Cr_new_T_185_9f4a5(__hash_table_c325::__emplace_unique_cc7e(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_WasmMemoryAddress_ref(
        this: *mut Self,
        __k: *const WasmMemoryAddress,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_b6b4>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_b6b4>>::new_T(__hash_table_c325::find_WasmMemoryAddress(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn insert_pair_70af_ref(
        this: *mut Self,
        __x: *mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>,
    ) -> pair_f726 {
        pair_f726::__Cr_new_T_185_9f4a5(__hash_table_3ef3::__emplace_unique_2247(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_InlinedAllocation_ptr_ref(
        this: *const Self,
        __k: *const *mut InlinedAllocation,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_7906>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_7906>>::__Cr_new_T_92fa9(
            __hash_table_3ef3::find_InlinedAllocation_ptr(&raw const (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        !__Cr_op_eq_T_T_7a4cb::<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>(
            Self::find_InlinedAllocation_ptr_ref(this, __k),
            Self::end_const(this),
        )
    }

    pub unsafe fn at(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
    ) -> *mut *mut ZoneUnorderedSet_InlinedAllocation_ptr {
        let i = Self::__Cr_find_T_88feb(this, __k);
        if __Cr_op_eq_T_T_95895::<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>(
            i,
            Self::end(this),
        ) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert___hash_map_const_iterator_d106(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator_19ab>,
        __x: *mut pair_const_i32_534b,
    ) -> __hash_map_iterator<__hash_iterator_2618> {
        __hash_map_iterator::<__hash_iterator_2618>::new_T(
            __hash_table_749a::__emplace_unique_6539(&raw mut (*this).__table_, __x).first,
        )
    }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn insert_pair_i32_V8DebuggerId_0(this: *mut Self, __x: *mut pair<i32, V8DebuggerId>) -> pair_2cea {
        pair_2cea::__Cr_new_T_185_9f4a5(__hash_table_2ec4::__emplace_unique_pair_i32_V8DebuggerId(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_i32_V8DebuggerId_0___hash_map_const_iterator_5a17(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_4254>>,
        __x: *mut pair<i32, V8DebuggerId>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_4254>> {
        Self::insert_pair_i32_V8DebuggerId_0(this, __x).first
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn insert_pair_u32_State_0(this: *mut Self, __x: *mut pair<u32, VariableTracker_State>) -> pair_58a8 {
        pair_58a8::__Cr_new_T_185_9f4a5(__hash_table_911c::__emplace_unique_pair_u32_State(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_u32_State_0___hash_map_const_iterator_b735(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_8ce2>>,
        __x: *mut pair<u32, VariableTracker_State>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_8ce2>> {
        Self::insert_pair_u32_State_0(this, __x).first
    }

    #[inline]
    pub unsafe fn __Cr_find_u32_ref_b95cd(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_8ce2>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_8ce2>>::new_T(__hash_table_911c::find_u32(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_571d4(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_8ce2>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_8ce2>>::__Cr_new_T_92fa9(
            __hash_table_911c::find_u32_const(&raw const (*this).__table_, __k),
        )
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn insert_pair_u32_VirtualObject_ptr_0(
        this: *mut Self,
        __x: *mut pair<u32, *mut VirtualObject>,
    ) -> pair_3228 {
        pair_3228::__Cr_new_T_185_9f4a5(__hash_table_6f27::__emplace_unique_pair_u32_VirtualObject_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_u32_VirtualObject_ptr_0___hash_map_const_iterator_ffa0(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_922c>>,
        __x: *mut pair<u32, *mut VirtualObject>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_922c>> {
        Self::insert_pair_u32_VirtualObject_ptr_0(this, __x).first
    }

    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_eaeea(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_922c>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_922c>>::__Cr_new_T_92fa9(
            __hash_table_6f27::find_u32_ref_const_1813(&raw const (*this).__table_, __k),
        )
    }
}

impl unordered_map_usize_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn insert_pair_usize_unique_ptr_i8_array_0(
        this: *mut Self,
        __x: *mut pair<usize, unique_ptr_i8_array>,
    ) -> pair_3543 {
        pair_3543::__Cr_new_T_185_9f4a5(__hash_table_660f::__emplace_unique_pair_usize_unique_ptr_i8_array(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    pub unsafe fn __Cr_op_index_usize_ref_50ed3(this: *mut Self, __k: *const usize) -> *mut unique_ptr_i8_array {
        &raw mut (*__hash_table_660f::__emplace_unique_c658(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn insert_cc10(
        this: *mut Self,
        __x: *mut pair<ThreadId, *mut Isolate_PerIsolateThreadData>,
    ) -> pair_b434 {
        pair_b434::__Cr_new_T_185_9f4a5(__hash_table_cb22::__emplace_unique_bcff(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn erase_ThreadId_ref(this: *mut Self, __k: *const ThreadId) -> usize {
        __hash_table_cb22::__erase_unique_ThreadId(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_ThreadId_ref(
        this: *mut Self,
        __k: *const ThreadId,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_7fb2>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_7fb2>>::new_T(__hash_table_cb22::find_ThreadId(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_Handle_String__9318 {
    #[inline]
    pub unsafe fn insert_5e2d(this: *mut Self, __x: *mut pair_Handle_String__Handle_Cell) -> pair_3c89 {
        pair_3c89::__Cr_new_T_185_9f4a5(__hash_table_c9aa::__emplace_unique_pair_Handle_String__Handle_Cell(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn insert_8e18(this: *mut Self, __x: *mut pair_const_Tagged_Map_7408) -> pair_4e26 {
        pair_4e26::__Cr_new_T_185_9f4a5(__hash_table_bda6::__emplace_unique_62b5(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_Tagged_Map_ref(
        this: *mut Self,
        __k: *const internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> __hash_map_iterator<__hash_iterator_d6f5> {
        __hash_map_iterator::<__hash_iterator_d6f5>::new_T(__hash_table_bda6::find_Tagged_Map(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn emplace_void_ptr_ref_void_ptr_ptr_ref(
        this: *mut Self,
        __args: *mut *const rt::c_void,
        __args_2: *mut *mut *const rt::c_void,
    ) -> pair_42ca {
        pair_42ca::__Cr_new_T_185_9f4a5(__hash_table_f48a::__emplace_unique_void_ptr_ref_void_ptr_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn emplace_i32_ref_df01(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>,
    ) -> pair_4263 {
        pair_4263::__Cr_new_T_185_9f4a5(__hash_table_5fe5::__emplace_unique_i32_ref_7b86(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_usize {
    #[inline]
    pub unsafe fn emplace_i32_ref_usize(this: *mut Self, __args: *mut i32, __args_2: *mut usize) -> pair_214f {
        pair_214f::__Cr_new_T_185_9f4a5(__hash_table_b105::__emplace_unique_i32_ref_usize(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_Constant_58c4 {
    #[inline]
    pub unsafe fn emplace_i32_ref_Constant_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut Constant,
    ) -> pair_5493 {
        pair_5493::__Cr_new_T_185_9f4a5(__hash_table_1b2b::__emplace_unique_i32_ref_Constant_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_i32_ref_const(
        this: *const Self,
        __k: *const i32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_baea>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_baea>>::__Cr_new_T_92fa9(
            __hash_table_1b2b::find_i32_const(&raw const (*this).__table_, __k),
        )
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn emplace_string_ref_Builtin_ref(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Builtin,
    ) -> pair_aed1 {
        pair_aed1::__Cr_new_T_185_9f4a5(__hash_table_1c7b::__emplace_unique_string_ref_Builtin_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_string_ref_53ee8(this: *mut Self, __k: *mut string) -> *mut i32 {
        &raw mut (*__hash_table_1c7b::__emplace_unique_0c7d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut string>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_vector_u32 {
    #[inline]
    pub unsafe fn emplace_i32_ref_vector_u32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector_BigO,
    ) -> pair_cd0e {
        pair_cd0e::__Cr_new_T_185_9f4a5(__hash_table_1832::__emplace_unique_i32_ref_vector_u32(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_u32_ref_ffdcb(this: *mut Self, __k: *mut u32) -> *mut vector_BigO {
        &raw mut (*__hash_table_1832::__emplace_unique_8b0a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn emplace_pair_u32_u32(this: *mut Self, __args: *mut pair<u32, u32>) -> pair_4a63 {
        pair_4a63::__Cr_new_T_185_9f4a5(__hash_table_6d31::__emplace_unique_pair_u32_u32(
            &raw mut (*this).__table_,
            __args,
        ))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const u32) -> bool {
        !__Cr_op_eq_T_T_7a4cb::<u32, u32>(Self::__Cr_find_u32_ref_const_0d91d(this, __k), Self::end_const(this))
    }

    pub unsafe fn __Cr_op_index_u32_ref_5e6c6(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*__hash_table_6d31::__emplace_unique_6f86(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn emplace_i32_usize_ptr_ref(this: *mut Self, __args: *mut i32, __args_2: *mut *mut usize) -> pair_d998 {
        pair_d998::__Cr_new_T_185_9f4a5(__hash_table_e274::__emplace_unique_i32_usize_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn emplace_usize_ref_u32(this: *mut Self, __args: *mut usize, __args_2: *mut u32) -> pair_f592 {
        pair_f592::__Cr_new_T_185_9f4a5(__hash_table_6b60::__emplace_unique_usize_ref_u32(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_usize_ref_const_1cfee(
        this: *const Self,
        __k: *const usize,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::__Cr_new_T_92fa9(
            __hash_table_6b60::__Cr_find_usize_usize_ref_const_1813_b6a03(&raw const (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        __hash_table_6b60::__reserve_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn emplace_836f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut usize>,
        __args_3: *mut tuple_Isolate_ptr_ref_f986,
    ) -> pair_a696 {
        pair_a696::__Cr_new_T_185_9f4a5(__hash_table_707d::__emplace_unique_43e9(
            &raw mut (*this).__table_,
            __args,
            __args_2,
            __args_3,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_9d801(this: *mut Self, __k: *const usize) -> usize {
        __hash_table_707d::__erase_unique_usize(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_clear_f405f(this: *mut Self) { __hash_table_707d::__Cr_clear_c1a9c(&raw mut (*this).__table_); }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn emplace_usize_ref_void_ptr_ref(
        this: *mut Self,
        __args: *const usize,
        __args_2: *const *mut rt::c_void,
    ) -> pair_7718 {
        pair_7718::__Cr_new_T_185_9f4a5(__hash_table_e94e::__emplace_unique_usize_ref_void_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_i32_ref(this: *mut Self, __args: *mut Builtin, __args_2: *mut i32) -> pair_3d0e {
        pair_3d0e::__Cr_new_T_185_9f4a5(__hash_table_1242::__emplace_unique_Builtin_ref_i32_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_Builtin_ref_797ab(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_301c>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_301c>>::new_T(__hash_table_1242::find_Builtin(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_Builtin_ref_ce67b(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        &raw mut (*__hash_table_1242::__emplace_unique_dbb0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Builtin>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_at_Builtin_ref_d059b(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        let i = Self::__Cr_find_Builtin_ref_797ab(this, __k);
        if __Cr_op_eq_T_T_95895::<Builtin, u32>(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_CallProbability_ref(
        this: *mut Self,
        __args: *const Builtin,
        __args_2: *mut CallProbability,
    ) -> pair_52da {
        pair_52da::__Cr_new_T_185_9f4a5(__hash_table_9120::__emplace_unique_Builtin_ref_CallProbability_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_Builtin_ref_const(
        this: *const Self,
        __k: *const Builtin,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_8afb>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_8afb>>::__Cr_new_T_92fa9(
            __hash_table_9120::__Cr_find_Builtin_ref_const_1813_62717(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn at_Builtin_ref_const(this: *const Self, __k: *const Builtin) -> *const CallProbability {
        let i = Self::find_Builtin_ref_const(this, __k);
        if __Cr_op_eq_T_T_7a4cb::<Builtin, CallProbability>(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl unordered_map_Builtin_Cluster_ptr {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_Cluster_ptr(
        this: *mut Self,
        __args: *mut Builtin,
        __args_2: *mut *mut Cluster,
    ) -> pair_a0e8 {
        pair_a0e8::__Cr_new_T_185_9f4a5(__hash_table_03b9::__emplace_unique_Builtin_ref_Cluster_ptr(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_Builtin_ref_b6aa1(this: *mut Self, __k: *const Builtin) -> *mut *mut Cluster {
        &raw mut (*__hash_table_03b9::__emplace_unique_dae3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Builtin>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_FunctionSig_85d3 {
    #[inline]
    pub unsafe fn emplace_FunctionSig_ref_049e(
        this: *mut Self,
        __args: *const Signature<ValueType>,
        __args_2: *mut ModuleTypeIndex,
    ) -> pair_da9b {
        pair_da9b::__Cr_new_T_185_9f4a5(__hash_table_e5af::__emplace_unique_FunctionSig_ref_db0f(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_FunctionSig_ref(
        this: *mut Self,
        __k: *const Signature<ValueType>,
    ) -> __hash_map_iterator<__hash_iterator_621f> {
        __hash_map_iterator::<__hash_iterator_621f>::new_T(__hash_table_e5af::find_FunctionSig(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn emplace_9fa3(
        this: *mut Self,
        __args: *mut Tagged_JSPrototype,
        __args_2: *mut V8HeapExplorer_NativeContextTagInfo,
    ) -> pair_8c02 {
        pair_8c02::__Cr_new_T_185_9f4a5(__hash_table_485b::__emplace_unique_3fa5(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_Tagged_HeapObject_ref_e0cd3(
        this: *mut Self,
        __k: *const Tagged_HeapObject,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_be0e>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_be0e>>::new_T(
            __hash_table_485b::__Cr_find_Tagged_HeapObject_Tagged_HeapObject_ref_1792_54b1a(
                &raw mut (*this).__table_,
                __k,
            ),
        )
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_ZoneVector_Node_ptr(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut ZoneVector<*mut Node>,
    ) -> pair_23c3 {
        pair_23c3::__Cr_new_T_185_9f4a5(__hash_table_e1fc::__emplace_unique_Node_ptr_ref_ZoneVector_Node_ptr(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_Node_ptr_ref(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_map_iterator<__hash_iterator_65d5> {
        __hash_map_iterator::<__hash_iterator_65d5>::new_T(
            __hash_table_e1fc::__Cr_find_Node_ptr_Node_ptr_ref_1792_52823(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn emplace_2067(
        this: *mut Self,
        __args: *mut V8Debugger_CachedStackFrameKey,
        __args_2: *mut shared_ptr<StackFrame, *mut StackFrame>,
    ) -> pair_ea53 {
        pair_ea53::__Cr_new_T_185_9f4a5(__hash_table_1af9::__emplace_unique_129b(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_CachedStackFrameKey_ref(
        this: *mut Self,
        __k: *const V8Debugger_CachedStackFrameKey,
    ) -> __hash_map_iterator<__hash_iterator_b114> {
        __hash_map_iterator::<__hash_iterator_b114>::new_T(__hash_table_1af9::find_CachedStackFrameKey(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn try_emplace_u32(
        this: *mut Self,
        __k: *const StrongAlias<JSDispatchHandleAliasTag, u32>,
        __args: *mut u32,
    ) -> pair_4b6f {
        pair_4b6f::__Cr_new_T_185_9f4a5(__hash_table_87dd::__emplace_unique_29a6(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const StrongAlias<JSDispatchHandleAliasTag, u32>>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__args),
        ))
    }

    #[inline]
    pub unsafe fn find_JSDispatchHandle_ref(
        this: *mut Self,
        __k: *const StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> __hash_map_iterator<__hash_iterator_ffdf> {
        __hash_map_iterator::<__hash_iterator_ffdf>::new_T(__hash_table_87dd::find_JSDispatchHandle(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn op_index_JSDispatchHandle_ref(
        this: *mut Self,
        __k: *const StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> *mut u32 {
        &raw mut (*__hash_table_87dd::__emplace_unique_67a1(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const StrongAlias<JSDispatchHandleAliasTag, u32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_8680 {
    #[inline]
    pub unsafe fn insert_or_assign_Block_ptr(
        this: *mut Self,
        __k: *const *const BasicBlock,
        __v: *mut *mut Block,
    ) -> pair_7e8a {
        let res = pair_7e8a::__Cr_new_T_185_9f4a5(__hash_table_35a9::__emplace_unique_BasicBlock_ptr_ref_Block_ptr(
            &raw mut (*this).__table_,
            __k,
            __v,
        ));
        if !res.second {
            (*res.first.op_arrow()).second = *__v;
        }
        res
    }

    pub unsafe fn op_index_BasicBlock_ptr_ref(this: *mut Self, __k: *const *const BasicBlock) -> *mut *mut Block {
        &raw mut (*__hash_table_35a9::__emplace_unique_75ec(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const BasicBlock>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_fc36 {
    #[inline]
    pub unsafe fn insert_or_assign_V_Any_ref(
        this: *mut Self,
        __k: *const *const NodeBase,
        __v: *mut V<Any>,
    ) -> pair_2018 {
        let res = pair_2018::__Cr_new_T_185_9f4a5(__hash_table_cd96::__emplace_unique_NodeBase_ptr_ref_V_Any_ref(
            &raw mut (*this).__table_,
            __k,
            __v,
        ));
        if !res.second {
            (*res.first.op_arrow()).second = (*__v).base;
        }
        res
    }
}

impl unordered_map_u32_cdc7 {
    #[inline]
    pub unsafe fn insert_or_assign_Handle_FixedUInt16Array_ref(
        this: *mut Self,
        __k: *const u32,
        __v: *mut Handle_FixedUInt16Array,
    ) -> pair_5d90 {
        let res = pair_5d90::__Cr_new_T_185_9f4a5(__hash_table_b91f::__emplace_unique_u32_ref_a4a6(
            &raw mut (*this).__table_,
            __k,
            __v,
        ));
        if !res.second {
            (*res.first.op_arrow()).second = *__v;
        }
        res
    }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn __Cr_clear_c4f11(this: *mut Self) { __hash_table_43eb::__Cr_clear_7d9d7(&raw mut (*this).__table_); }

    pub unsafe fn op_index_MemoryChunk_ptr_ref(
        this: *mut Self,
        __k: *const *mut MemoryChunk,
    ) -> *mut vector_pair_usize_usize {
        &raw mut (*__hash_table_43eb::__emplace_unique_cc8b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut MemoryChunk>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn __Cr_clear_d5206(this: *mut Self) { __hash_table_9b45::__Cr_clear_b7f9a(&raw mut (*this).__table_); }

    pub unsafe fn op_index_void_ptr_ref(
        this: *mut Self,
        __k: *const *mut rt::c_void,
    ) -> *mut weak_ptr<AsyncStackTrace> {
        &raw mut (*__hash_table_9b45::__emplace_unique_38c3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut rt::c_void>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn find_CodeEntryAndPosition_ref(
        this: *mut Self,
        __k: *const CodeEntryAndPosition,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_9a32>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_9a32>>::new_T(
            __hash_table_2945::find_CodeEntryAndPosition(&raw mut (*this).__table_, __k),
        )
    }

    pub unsafe fn op_index_CodeEntryAndPosition_ref(
        this: *mut Self,
        __k: *mut CodeEntryAndPosition,
    ) -> *mut *mut ProfileNode {
        &raw mut (*__hash_table_2945::__emplace_unique_e736(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut CodeEntryAndPosition>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_0420 {
    #[inline]
    pub unsafe fn find_Handle_HeapObject_ref(
        this: *mut Self,
        __k: *const Handle<HeapObject>,
    ) -> __hash_map_iterator<__hash_iterator_7b5b> {
        __hash_map_iterator::<__hash_iterator_7b5b>::new_T(__hash_table_203c::find_Handle_HeapObject(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn op_index_Handle_HeapObject_ref(this: *mut Self, __k: *const Handle<HeapObject>) -> *mut usize {
        &raw mut (*__hash_table_203c::__emplace_unique_eaa0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Handle<HeapObject>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_InstanceType_fa78 {
    #[inline]
    pub unsafe fn find_InstanceType_ref(
        this: *mut Self,
        __k: *const InstanceType,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_55d5>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_55d5>>::new_T(__hash_table_ef08::find_InstanceType(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_InstanceType_ref_33b21(
        this: *mut Self,
        __k: *const InstanceType,
    ) -> *mut unordered_map_string_i32 {
        &raw mut (*__hash_table_ef08::__emplace_unique_9f47(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const InstanceType>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_InstanceType_ref_57962(
        this: *mut Self,
        __k: *mut InstanceType,
    ) -> *mut unordered_map_string_i32 {
        &raw mut (*__hash_table_ef08::__emplace_unique_ea02(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut InstanceType>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn __Cr_find_Tagged_HeapObject_ref_519b2(
        this: *mut Self,
        __k: *const Tagged_HeapObject,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_105c>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_105c>>::new_T(
            __hash_table_2a2a::__Cr_find_Tagged_HeapObject_Tagged_HeapObject_ref_1792_2246d(
                &raw mut (*this).__table_,
                __k,
            ),
        )
    }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn find_ImportWrapperCacheKey_ref(
        this: *mut Self,
        __k: *const ImportWrapperCacheKey,
    ) -> __hash_map_iterator<__hash_iterator_004f> {
        __hash_map_iterator::<__hash_iterator_004f>::new_T(__hash_table_0bbf::find_ImportWrapperCacheKey(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn op_index_ImportWrapperCacheKey_ref(
        this: *mut Self,
        __k: *const ImportWrapperCacheKey,
    ) -> *mut weak_ptr<WasmWrapperHandle> {
        &raw mut (*__hash_table_0bbf::__emplace_unique_75f9(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const ImportWrapperCacheKey>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn find_StackEntryWrapperCacheKey_ref(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> __hash_map_iterator<__hash_iterator_2d35> {
        __hash_map_iterator::<__hash_iterator_2d35>::new_T(__hash_table_0adc::find_StackEntryWrapperCacheKey(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn op_index_StackEntryWrapperCacheKey_ref(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> *mut weak_ptr<WasmWrapperHandle> {
        &raw mut (*__hash_table_0adc::__emplace_unique_b154(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const StackEntryWrapperCacheKey>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_find_usize_ref_const_47c50(
        this: *const Self,
        __k: *const usize,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_9506>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_9506>>::__Cr_new_T_92fa9(
            __hash_table_c4d3::find_usize_ref_const_1813(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_usize_ref_045c2(this: *mut Self, __k: *const usize) -> *mut usize {
        &raw mut (*__hash_table_c4d3::__emplace_unique_ae62(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn at_usize_ref(this: *const Self, __k: *const usize) -> *const usize {
        let i = Self::__Cr_find_usize_ref_const_47c50(this, __k);
        if __Cr_op_eq_T_T_7a4cb::<usize, usize>(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn find_Tagged_HeapObject_ref_const(
        this: *const Self,
        __k: *const Tagged_HeapObject,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_0ddd>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0ddd>>::__Cr_new_T_92fa9(
            __hash_table_2529::__Cr_find_Tagged_HeapObject_Tagged_HeapObject_ref_const_1813_d6f96(
                &raw const (*this).__table_,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn count_Tagged_HeapObject_ref(this: *const Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_2529::__Cr___count_unique_Tagged_HeapObject_Tagged_HeapObject_ref_const_1999_9bb27(
            &raw const (*this).__table_,
            __k,
        )
    }
}

impl unordered_map_OpIndex_5fec {
    #[inline]
    pub unsafe fn find_OpIndex_ref_const(
        this: *const Self,
        __k: *const OpIndex,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_4776>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_4776>>::__Cr_new_T_92fa9(
            __hash_table_d854::__Cr_find_OpIndex_OpIndex_ref_const_1813_03497(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_OpIndex_ref_3ec7c(this: *mut Self, __k: *mut OpIndex) -> *mut ValueType {
        &raw mut (*__hash_table_d854::__emplace_unique_9d89(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut OpIndex>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_5c9f {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u32) -> usize {
        __hash_table_1a49::__count_unique_u32(&raw const (*this).__table_, __k)
    }

    pub unsafe fn op_index_u32_ref(this: *mut Self, __k: *const u32) -> *mut *mut ZoneList<CharacterRange> {
        &raw mut (*__hash_table_1a49::__emplace_unique_86d4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn contains_BasicBlock_ptr_ref(this: *const Self, __k: *const *const BasicBlock) -> bool {
        !__Cr_op_eq_T_T_7a4cb::<*const BasicBlock, *const BasicBlock>(
            Self::__Cr_find_T_const_f1e15(this, __k),
            Self::end_const(this),
        )
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn contains_ValueNode_ptr_ref(this: *const Self, __k: *const *mut ValueNode) -> bool {
        !__Cr_op_eq_T_T_7a4cb::<*mut ValueNode, *mut crate::src::maglev::maglev_ir::VirtualObject>(
            Self::__Cr_find_T_const_cec81(this, __k),
            Self::end_const(this),
        )
    }

    pub unsafe fn at_ValueNode_ptr_ref(
        this: *mut Self,
        __k: *const *mut ValueNode,
    ) -> *mut *mut crate::src::maglev::maglev_ir::VirtualObject {
        let i = Self::__Cr_find_T_ce133(this, __k);
        if __Cr_op_eq_T_T_95895::<*mut ValueNode, *mut crate::src::maglev::maglev_ir::VirtualObject>(i, Self::end(this))
        {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    pub unsafe fn op_index_LoadOp_ptr_ref(
        this: *mut Self,
        __k: *const *const LoadOp,
    ) -> *mut *const Simd128ReplaceLaneOp {
        &raw mut (*__hash_table_bdc2::__emplace_unique_739a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const LoadOp>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_i32 {
    pub unsafe fn __Cr_op_index_i32_ref_07983(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__hash_table_89cd::__emplace_unique_0514(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_vector_i32 {
    pub unsafe fn __Cr_op_index_i32_ref_e493c(this: *mut Self, __k: *const i32) -> *mut vector_i32 {
        &raw mut (*__hash_table_e7d5::__emplace_unique_978d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Global_Value {
    pub unsafe fn __Cr_op_index_i32_ref_f7585(this: *mut Self, __k: *const i32) -> *mut Global<Value> {
        &raw mut (*__hash_table_9597::__emplace_unique_bac3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Handle_ScopeInfo {
    pub unsafe fn __Cr_op_index_i32_ref_891ba(this: *mut Self, __k: *const i32) -> *mut Handle<ScopeInfo> {
        &raw mut (*__hash_table_252c::__emplace_unique_c2ab(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Node_ptr_6f58 {
    pub unsafe fn __Cr_op_index_i32_ref_8fa26(this: *mut Self, __k: *const i32) -> *mut *mut Node {
        &raw mut (*__hash_table_fd44::__emplace_unique_7bc0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_isize_Node_ptr_dfcb {
    pub unsafe fn op_index_isize_ref(this: *mut Self, __k: *const isize) -> *mut *mut Node {
        &raw mut (*__hash_table_b6ed::__emplace_unique_ae4a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const isize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_i32_i8_0fc6 {
    pub unsafe fn op_index_pair_i32_i8_ref(this: *mut Self, __k: *const pair<i32, i8>) -> *mut *mut Node {
        &raw mut (*__hash_table_d300::__emplace_unique_4d3a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const pair<i32, i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_isize_i8_38fc {
    pub unsafe fn op_index_pair_isize_i8_ref(this: *mut Self, __k: *const pair<isize, i8>) -> *mut *mut Node {
        &raw mut (*__hash_table_ee5b::__emplace_unique_49cf(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const pair<isize, i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_vector_usize {
    pub unsafe fn __Cr_op_index_usize_ref_9143f(
        this: *mut Self,
        __k: *const usize,
    ) -> *mut vector_ElementOfImplCorpusType {
        &raw mut (*__hash_table_1382::__emplace_unique_dc94(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    pub unsafe fn __Cr_op_index_usize_ref_9979c(this: *mut Self, __k: *const usize) -> *mut weak_ptr<AsyncStackTrace> {
        &raw mut (*__hash_table_00f3::__emplace_unique_bafa(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_Cancelable_ptr {
    pub unsafe fn __Cr_op_index_usize_ref_89ea6(this: *mut Self, __k: *const usize) -> *mut *mut Cancelable {
        &raw mut (*__hash_table_7d97::__emplace_unique_2923(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Node_ptr_bool_2f43 {
    pub unsafe fn __Cr_op_index_Node_ptr_ref_621c8(this: *mut Self, __k: *const *mut Node) -> *mut bool {
        &raw mut (*__hash_table_6669::__emplace_unique_3547(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Node>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Node_ptr_i32_78a0 {
    pub unsafe fn __Cr_op_index_Node_ptr_ref_24428(this: *mut Self, __k: *const *mut Node) -> *mut i32 {
        &raw mut (*__hash_table_327a::__emplace_unique_238c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Node>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_60a2 {
    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_fb064(
        this: *mut Self,
        __k: *const *mut NativeModule,
    ) -> *mut vector_WasmCode_ptr {
        &raw mut (*__hash_table_16e8::__emplace_unique_238e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut NativeModule>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    pub unsafe fn op_index_DeoptFrame_ptr_ref(this: *mut Self, __k: *mut *const DeoptFrame) -> *mut i32 {
        &raw mut (*__hash_table_bb43::__emplace_unique_c7e4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *const DeoptFrame>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    pub unsafe fn __Cr_op_index_i32_ref_34e38(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        &raw mut (*__hash_table_f5f8::__emplace_unique_177b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_a718 {
    pub unsafe fn __Cr_op_index_i32_ref_3b842(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        &raw mut (*__hash_table_ee0a::__emplace_unique_313f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Variable_3ca3 {
    pub unsafe fn __Cr_op_index_i32_ref_55c39(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        &raw mut (*__hash_table_ab3d::__emplace_unique_c4af(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    pub unsafe fn op_index_pair_i32_i32_ref(this: *mut Self, __k: *mut pair<i32, i32>) -> *mut i32 {
        &raw mut (*__hash_table_4086::__emplace_unique_f52f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut pair<i32, i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_InstanceType {
    pub unsafe fn __Cr_op_index_string_ref_5a87e(this: *mut Self, __k: *mut string) -> *mut InstanceType {
        &raw mut (*__hash_table_4b22::__emplace_unique_729d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut string>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_MutablePage_ptr_55cf {
    pub unsafe fn __Cr_op_index_MutablePage_ptr_ref_75c14(this: *mut Self, __k: *mut *mut MutablePage) -> *mut isize {
        &raw mut (*__hash_table_2024::__emplace_unique_7679(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut MutablePage>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_multimap_Isolate_ptr_CpuProfiler_ptr {
    pub __table_: __hash_table_0467,
}

impl unordered_multimap_Isolate_ptr_CpuProfiler_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0467::__Cr_new_a63f9() } }

    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_b4fd(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_3fde>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::new_T(
            __hash_table_0467::__emplace_multi_Isolate_ptr_ref_d6ab(&raw mut (*this).__table_, __args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_map_iterator<__hash_iterator<*mut __hash_node_3fde>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_3fde>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::new_T(__hash_table_0467::__Cr_erase_T_4d0b1(
            &raw mut (*this).__table_,
            __hash_const_iterator::<*mut __hash_node_3fde>::__Cr_new_T_f085d(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const *mut Isolate) -> pair_cad7 {
        pair_cad7::new_9291(__hash_table_0467::__equal_range_multi_Isolate_ptr(&raw mut (*this).__table_, __k))
    }
}
