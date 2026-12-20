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
use crate::include::v8_persistent_handle::Global_Value;
use crate::lib::__functional::hash::__hash_impl_usize;
use crate::lib::__functional::operations::{equal_to_string, equal_to_usize};
use crate::lib::__hash_table::{__hash_const_iterator_d6d5, __hash_table_c4d3, op_eq___hash_const_iterator_d6d5_ref};
use crate::lib::__memory::shared_ptr::{
    shared_ptr_AsyncStackTrace, shared_ptr_InjectedScript, shared_ptr_InspectedContext, shared_ptr_StackFrame,
    shared_ptr_V8DebuggerScript, shared_ptr_WasmWrapperHandle, weak_ptr_AsyncStackTrace, weak_ptr_WasmWrapperHandle,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__utility::pair::{pair_const_usize_usize, pair_i32_i32};
use crate::lib::__utility::piecewise_construct::{piecewise_construct_, piecewise_construct_t};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};
use crate::lib::unordered_map::{__hash_map_const_iterator_1177, unordered_map_usize_usize};
use crate::src::ast::scopes::Scope;
use crate::src::base::small_vector::SmallVector_i32_32;
use crate::src::base::strong_alias::{JSDispatchHandle, hash_JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray_u8;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::{
    InstructionSelector_FrameStateInput_Equal, InstructionSelector_FrameStateInput_Hash,
};
use crate::src::compiler::backend::jump_threading::GapJumpRecord_RpoNumberHash;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Equal, FeedbackSource_Hash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTarget_Equal, PropertyAccessTarget_Hash};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Any};
use crate::src::compiler::turboshaft::operations::{LoadOp, Simd128ReplaceLaneOp};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::base::hashing::{
    hash_FunctionSig, hash_InlinedAllocation_ptr, hash_Node_ptr, hash_OpIndex, hash_WasmMemoryAddress,
    hash_const_BasicBlock_ptr, hash_const_Block_ptr, hash_const_LoadOp_ptr, hash_const_NodeBase_ptr,
    hash_const_Simd128ReplaceLaneOp_ptr, hash_isize, hash_pair_i32_i32, hash_pair_i32_i8, hash_pair_isize_i8,
    hash_tuple_ValueNode_ptr_i32,
};
use crate::src::copies::lib::__functional::hash::{
    __hash_impl_Builtin, __hash_impl_Bytecode, __hash_impl_InstanceType, __hash_impl_i32, __hash_impl_u32,
    hash_AsyncCompileJob_ptr, hash_Isolate_ptr, hash_NativeModule_ptr, hash_PageMemoryRegion_ptr, hash_Sample_ptr,
    hash_Scope_ptr, hash_V8DebuggerAgentImpl_ptr, hash_V8RuntimeAgentImpl_ptr, hash_ValueNode_ptr,
    hash_const_DeoptFrame_ptr, hash_const_VirtualObject_ptr, hash_const_WasmCode_ptr, hash_const_void_ptr, hash_i32,
    hash_u32, hash_void_ptr,
};
use crate::src::copies::lib::__functional::operations::{
    equal_to_AsyncCompileJob_ptr, equal_to_BasePage_ptr, equal_to_Builtin, equal_to_Bytecode, equal_to_FunctionSig,
    equal_to_ImportWrapperCacheKey, equal_to_InlinedAllocation_ptr, equal_to_InstanceType, equal_to_Isolate_ptr,
    equal_to_JSDispatchHandle, equal_to_MemoryChunk_ptr, equal_to_MutablePage_ptr, equal_to_NativeModule_ptr,
    equal_to_Node_ptr, equal_to_OpIndex, equal_to_PageMemoryRegion_ptr, equal_to_RpoNumber, equal_to_Sample_ptr,
    equal_to_Scope_ptr, equal_to_StackEntryWrapperCacheKey, equal_to_String16, equal_to_Tagged_EphemeronHashTable,
    equal_to_Tagged_HeapObject, equal_to_Tagged_Map, equal_to_ThreadId, equal_to_V8DebuggerAgentImpl_ptr,
    equal_to_V8RuntimeAgentImpl_ptr, equal_to_ValueNode_ptr, equal_to_WasmMemoryAddress, equal_to_const_BasicBlock_ptr,
    equal_to_const_Block_ptr, equal_to_const_DeoptFrame_ptr, equal_to_const_LoadOp_ptr, equal_to_const_NodeBase_ptr,
    equal_to_const_Simd128ReplaceLaneOp_ptr, equal_to_const_VirtualObject_ptr, equal_to_const_WasmCode_ptr,
    equal_to_const_void_ptr, equal_to_i32, equal_to_isize, equal_to_pair_i32_i32, equal_to_pair_i32_i8,
    equal_to_pair_isize_i8, equal_to_tuple_ValueNode_ptr_i32, equal_to_u32, equal_to_void_ptr,
};
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator_02ea, __hash_const_iterator_0422, __hash_const_iterator_0992, __hash_const_iterator_0b9f,
    __hash_const_iterator_0c13, __hash_const_iterator_139e, __hash_const_iterator_1445, __hash_const_iterator_172c,
    __hash_const_iterator_17a9, __hash_const_iterator_19ab, __hash_const_iterator_1ca5, __hash_const_iterator_20e9,
    __hash_const_iterator_2347, __hash_const_iterator_2b57, __hash_const_iterator_2fc8, __hash_const_iterator_41b0,
    __hash_const_iterator_44d5, __hash_const_iterator_487a, __hash_const_iterator_4f6d, __hash_const_iterator_517d,
    __hash_const_iterator_54ae, __hash_const_iterator_5a8d, __hash_const_iterator_5adf, __hash_const_iterator_6086,
    __hash_const_iterator_63c3, __hash_const_iterator_6664, __hash_const_iterator_66ba, __hash_const_iterator_6e96,
    __hash_const_iterator_722d, __hash_const_iterator_7247, __hash_const_iterator_733b, __hash_const_iterator_7ff2,
    __hash_const_iterator_7ff4, __hash_const_iterator_81c4, __hash_const_iterator_850f, __hash_const_iterator_8b50,
    __hash_const_iterator_9105, __hash_const_iterator_938d, __hash_const_iterator_94d7, __hash_const_iterator_9a38,
    __hash_const_iterator_a524, __hash_const_iterator_ad72, __hash_const_iterator_b480, __hash_const_iterator_b4c0,
    __hash_const_iterator_be68, __hash_const_iterator_befc, __hash_const_iterator_c594, __hash_const_iterator_c6cd,
    __hash_const_iterator_ca43, __hash_const_iterator_cb1e, __hash_const_iterator_cce5, __hash_const_iterator_cfdd,
    __hash_const_iterator_dd4b, __hash_const_iterator_de52, __hash_const_iterator_e486, __hash_const_iterator_ebed,
    __hash_const_iterator_edd3, __hash_iterator_004f, __hash_iterator_0092, __hash_iterator_00db, __hash_iterator_0399,
    __hash_iterator_0646, __hash_iterator_0794, __hash_iterator_083d, __hash_iterator_0910, __hash_iterator_0ae0,
    __hash_iterator_0ce8, __hash_iterator_0e43, __hash_iterator_10a3, __hash_iterator_1686, __hash_iterator_18b6,
    __hash_iterator_1be2, __hash_iterator_1d7e, __hash_iterator_2039, __hash_iterator_22bc, __hash_iterator_2436,
    __hash_iterator_24f7, __hash_iterator_2618, __hash_iterator_273b, __hash_iterator_278c, __hash_iterator_2898,
    __hash_iterator_28a9, __hash_iterator_29a7, __hash_iterator_29c7, __hash_iterator_29f6, __hash_iterator_2d35,
    __hash_iterator_322c, __hash_iterator_328f, __hash_iterator_3431, __hash_iterator_36ff, __hash_iterator_3c75,
    __hash_iterator_46a2, __hash_iterator_47a0, __hash_iterator_4955, __hash_iterator_4965, __hash_iterator_49d1,
    __hash_iterator_4b33, __hash_iterator_4b7d, __hash_iterator_4d51, __hash_iterator_5206, __hash_iterator_5207,
    __hash_iterator_5234, __hash_iterator_5304, __hash_iterator_5359, __hash_iterator_535a, __hash_iterator_57ce,
    __hash_iterator_598b, __hash_iterator_5b61, __hash_iterator_5bba, __hash_iterator_5e23, __hash_iterator_5e59,
    __hash_iterator_5ebb, __hash_iterator_60ae, __hash_iterator_621f, __hash_iterator_629a, __hash_iterator_64cc,
    __hash_iterator_65d5, __hash_iterator_67bc, __hash_iterator_68a5, __hash_iterator_6a5e, __hash_iterator_6a6c,
    __hash_iterator_6ffe, __hash_iterator_7341, __hash_iterator_7535, __hash_iterator_75f2, __hash_iterator_7868,
    __hash_iterator_7869, __hash_iterator_7b5b, __hash_iterator_7d0b, __hash_iterator_7d6d, __hash_iterator_7d72,
    __hash_iterator_7e3c, __hash_iterator_7f98, __hash_iterator_8167, __hash_iterator_846e, __hash_iterator_8551,
    __hash_iterator_88c8, __hash_iterator_9128, __hash_iterator_9176, __hash_iterator_92bd, __hash_iterator_966a,
    __hash_iterator_985d, __hash_iterator_9a5f, __hash_iterator_9b64, __hash_iterator_9f2a, __hash_iterator_a10e,
    __hash_iterator_a716, __hash_iterator_ac7d, __hash_iterator_ae29, __hash_iterator_af18, __hash_iterator_af9e,
    __hash_iterator_b055, __hash_iterator_b0c5, __hash_iterator_b114, __hash_iterator_b20e, __hash_iterator_b36f,
    __hash_iterator_b7d4, __hash_iterator_b9d3, __hash_iterator_ba9d, __hash_iterator_baf0, __hash_iterator_bdd4,
    __hash_iterator_beac, __hash_iterator_c3e7, __hash_iterator_c3f5, __hash_iterator_cb27, __hash_iterator_cd8d,
    __hash_iterator_cdaf, __hash_iterator_d0d2, __hash_iterator_d11f, __hash_iterator_d12a, __hash_iterator_d2b8,
    __hash_iterator_d34d, __hash_iterator_d41a, __hash_iterator_d6f5, __hash_iterator_d951, __hash_iterator_db80,
    __hash_iterator_dec6, __hash_iterator_e31d, __hash_iterator_e3ed, __hash_iterator_ece2, __hash_iterator_f489,
    __hash_iterator_f6bd, __hash_iterator_f862, __hash_iterator_feec, __hash_iterator_ffdf, __hash_table_00f3,
    __hash_table_011e, __hash_table_03b1, __hash_table_03b9, __hash_table_0467, __hash_table_070f, __hash_table_0adc,
    __hash_table_0b07, __hash_table_0bbf, __hash_table_0cf7, __hash_table_0ff6, __hash_table_101e, __hash_table_1052,
    __hash_table_1199, __hash_table_11ef, __hash_table_1242, __hash_table_1295, __hash_table_12b4, __hash_table_1382,
    __hash_table_16e8, __hash_table_1832, __hash_table_1a49, __hash_table_1af9, __hash_table_1b2b, __hash_table_1c7b,
    __hash_table_1e0f, __hash_table_1e69, __hash_table_1ed3, __hash_table_2024, __hash_table_203c, __hash_table_212d,
    __hash_table_240d, __hash_table_2529, __hash_table_252c, __hash_table_2945, __hash_table_2a24, __hash_table_2a2a,
    __hash_table_2bfe, __hash_table_2ec4, __hash_table_327a, __hash_table_35a9, __hash_table_36f8, __hash_table_377b,
    __hash_table_3ef3, __hash_table_3f4f, __hash_table_4086, __hash_table_43eb, __hash_table_44bf, __hash_table_4568,
    __hash_table_45ab, __hash_table_4784, __hash_table_485b, __hash_table_4873, __hash_table_4976, __hash_table_497d,
    __hash_table_4ac0, __hash_table_4b22, __hash_table_4b63, __hash_table_5701, __hash_table_5b26, __hash_table_5c9d,
    __hash_table_5e05, __hash_table_5f4a, __hash_table_5fe5, __hash_table_6326, __hash_table_64e0, __hash_table_660f,
    __hash_table_6669, __hash_table_6725, __hash_table_6b60, __hash_table_6d31, __hash_table_6f27, __hash_table_707d,
    __hash_table_749a, __hash_table_789d, __hash_table_7a35, __hash_table_7b12, __hash_table_7d97, __hash_table_8204,
    __hash_table_87dd, __hash_table_88c8, __hash_table_89cd, __hash_table_8b75, __hash_table_911c, __hash_table_9120,
    __hash_table_93fc, __hash_table_94d4, __hash_table_9597, __hash_table_95f8, __hash_table_9b45, __hash_table_9b5e,
    __hash_table_9c3e, __hash_table_9ebc, __hash_table_a41f, __hash_table_a850, __hash_table_aa25, __hash_table_aa70,
    __hash_table_ab3d, __hash_table_ac36, __hash_table_acd9, __hash_table_b057, __hash_table_b105, __hash_table_b4cd,
    __hash_table_b5ba, __hash_table_b6ed, __hash_table_b91f, __hash_table_bb43, __hash_table_bda6, __hash_table_bdc2,
    __hash_table_bec4, __hash_table_c325, __hash_table_c338, __hash_table_c6ac, __hash_table_c7da, __hash_table_c9aa,
    __hash_table_cb22, __hash_table_cd96, __hash_table_d164, __hash_table_d300, __hash_table_d3be, __hash_table_d59b,
    __hash_table_d6d7, __hash_table_d806, __hash_table_d854, __hash_table_e190, __hash_table_e1fc, __hash_table_e274,
    __hash_table_e5af, __hash_table_e7d5, __hash_table_e94e, __hash_table_ee0a, __hash_table_ee5b, __hash_table_ef08,
    __hash_table_efee, __hash_table_f48a, __hash_table_f5f8, __hash_table_f629, __hash_table_fd44, __hash_table_fd5f,
    __hash_table_ff4b, __hash_table_fffa, op_eq___hash_const_iterator_02ea_ref, op_eq___hash_const_iterator_0992_ref,
    op_eq___hash_const_iterator_0c13_ref, op_eq___hash_const_iterator_139e_ref, op_eq___hash_const_iterator_17a9_ref,
    op_eq___hash_const_iterator_1ca5_ref, op_eq___hash_const_iterator_20e9_ref, op_eq___hash_const_iterator_2347_ref,
    op_eq___hash_const_iterator_2b57_ref, op_eq___hash_const_iterator_2fc8_ref, op_eq___hash_const_iterator_41b0_ref,
    op_eq___hash_const_iterator_487a_ref, op_eq___hash_const_iterator_4f6d_ref, op_eq___hash_const_iterator_5a8d_ref,
    op_eq___hash_const_iterator_5adf_ref, op_eq___hash_const_iterator_63c3_ref, op_eq___hash_const_iterator_6664_ref,
    op_eq___hash_const_iterator_6e96_ref, op_eq___hash_const_iterator_733b_ref, op_eq___hash_const_iterator_7ff2_ref,
    op_eq___hash_const_iterator_7ff4_ref, op_eq___hash_const_iterator_850f_ref, op_eq___hash_const_iterator_8b50_ref,
    op_eq___hash_const_iterator_9105_ref, op_eq___hash_const_iterator_938d_ref, op_eq___hash_const_iterator_94d7_ref,
    op_eq___hash_const_iterator_9a38_ref, op_eq___hash_const_iterator_a524_ref, op_eq___hash_const_iterator_ad72_ref,
    op_eq___hash_const_iterator_b480_ref, op_eq___hash_const_iterator_b4c0_ref, op_eq___hash_const_iterator_be68_ref,
    op_eq___hash_const_iterator_c6cd_ref, op_eq___hash_const_iterator_cb1e_ref, op_eq___hash_const_iterator_cce5_ref,
    op_eq___hash_const_iterator_cfdd_ref, op_eq___hash_const_iterator_de52_ref, op_eq___hash_const_iterator_e486_ref,
    op_eq___hash_const_iterator_ebed_ref, op_eq___hash_const_iterator_edd3_ref, op_eq___hash_iterator_0092_ref,
    op_eq___hash_iterator_00db_ref, op_eq___hash_iterator_0399_ref, op_eq___hash_iterator_0646_ref,
    op_eq___hash_iterator_0794_ref, op_eq___hash_iterator_083d_ref, op_eq___hash_iterator_0910_ref,
    op_eq___hash_iterator_0e43_ref, op_eq___hash_iterator_10a3_ref, op_eq___hash_iterator_1686_ref,
    op_eq___hash_iterator_18b6_ref, op_eq___hash_iterator_1d7e_ref, op_eq___hash_iterator_2039_ref,
    op_eq___hash_iterator_22bc_ref, op_eq___hash_iterator_2436_ref, op_eq___hash_iterator_24f7_ref,
    op_eq___hash_iterator_2618_ref, op_eq___hash_iterator_273b_ref, op_eq___hash_iterator_278c_ref,
    op_eq___hash_iterator_2898_ref, op_eq___hash_iterator_29a7_ref, op_eq___hash_iterator_29c7_ref,
    op_eq___hash_iterator_29f6_ref, op_eq___hash_iterator_2d35_ref, op_eq___hash_iterator_3431_ref,
    op_eq___hash_iterator_36ff_ref, op_eq___hash_iterator_3c75_ref, op_eq___hash_iterator_46a2_ref,
    op_eq___hash_iterator_47a0_ref, op_eq___hash_iterator_4955_ref, op_eq___hash_iterator_4965_ref,
    op_eq___hash_iterator_4b33_ref, op_eq___hash_iterator_4b7d_ref, op_eq___hash_iterator_4d51_ref,
    op_eq___hash_iterator_5206_ref, op_eq___hash_iterator_5207_ref, op_eq___hash_iterator_5304_ref,
    op_eq___hash_iterator_5359_ref, op_eq___hash_iterator_535a_ref, op_eq___hash_iterator_57ce_ref,
    op_eq___hash_iterator_598b_ref, op_eq___hash_iterator_5b61_ref, op_eq___hash_iterator_5bba_ref,
    op_eq___hash_iterator_5e23_ref, op_eq___hash_iterator_60ae_ref, op_eq___hash_iterator_621f_ref,
    op_eq___hash_iterator_629a_ref, op_eq___hash_iterator_64cc_ref, op_eq___hash_iterator_65d5_ref,
    op_eq___hash_iterator_67bc_ref, op_eq___hash_iterator_68a5_ref, op_eq___hash_iterator_6a5e_ref,
    op_eq___hash_iterator_6a6c_ref, op_eq___hash_iterator_6ffe_ref, op_eq___hash_iterator_7341_ref,
    op_eq___hash_iterator_7535_ref, op_eq___hash_iterator_75f2_ref, op_eq___hash_iterator_7868_ref,
    op_eq___hash_iterator_7b5b_ref, op_eq___hash_iterator_7d0b_ref, op_eq___hash_iterator_7d6d_ref,
    op_eq___hash_iterator_7d72_ref, op_eq___hash_iterator_7e3c_ref, op_eq___hash_iterator_7f98_ref,
    op_eq___hash_iterator_846e_ref, op_eq___hash_iterator_88c8_ref, op_eq___hash_iterator_9128_ref,
    op_eq___hash_iterator_92bd_ref, op_eq___hash_iterator_966a_ref, op_eq___hash_iterator_985d_ref,
    op_eq___hash_iterator_9a5f_ref, op_eq___hash_iterator_9b64_ref, op_eq___hash_iterator_9f2a_ref,
    op_eq___hash_iterator_a716_ref, op_eq___hash_iterator_ac7d_ref, op_eq___hash_iterator_ae29_ref,
    op_eq___hash_iterator_af18_ref, op_eq___hash_iterator_af9e_ref, op_eq___hash_iterator_b055_ref,
    op_eq___hash_iterator_b0c5_ref, op_eq___hash_iterator_b114_ref, op_eq___hash_iterator_b7d4_ref,
    op_eq___hash_iterator_b9d3_ref, op_eq___hash_iterator_ba9d_ref, op_eq___hash_iterator_bdd4_ref,
    op_eq___hash_iterator_beac_ref, op_eq___hash_iterator_c3e7_ref, op_eq___hash_iterator_c3f5_ref,
    op_eq___hash_iterator_cb27_ref, op_eq___hash_iterator_d0d2_ref, op_eq___hash_iterator_d11f_ref,
    op_eq___hash_iterator_d12a_ref, op_eq___hash_iterator_d2b8_ref, op_eq___hash_iterator_d34d_ref,
    op_eq___hash_iterator_d41a_ref, op_eq___hash_iterator_d6f5_ref, op_eq___hash_iterator_d951_ref,
    op_eq___hash_iterator_db80_ref, op_eq___hash_iterator_dec6_ref, op_eq___hash_iterator_e31d_ref,
    op_eq___hash_iterator_e3ed_ref, op_eq___hash_iterator_ece2_ref, op_eq___hash_iterator_f489_ref,
    op_eq___hash_iterator_f6bd_ref, op_eq___hash_iterator_feec_ref, op_eq___hash_iterator_ffdf_ref,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr_pointer_traits_89f2_989f2, __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e,
    __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a, pointer_traits_00ae, pointer_traits_00ca,
    pointer_traits_0216, pointer_traits_0256, pointer_traits_02be, pointer_traits_036e, pointer_traits_08fd,
    pointer_traits_0a64, pointer_traits_1227, pointer_traits_19c3, pointer_traits_19d4, pointer_traits_21ab,
    pointer_traits_2331, pointer_traits_2f18, pointer_traits_34ad, pointer_traits_3a96, pointer_traits_3d4e,
    pointer_traits_3eda, pointer_traits_3f21, pointer_traits_4002, pointer_traits_42a9, pointer_traits_43ae,
    pointer_traits_47f4, pointer_traits_513a, pointer_traits_527a, pointer_traits_53da, pointer_traits_5413,
    pointer_traits_548c, pointer_traits_56c9, pointer_traits_5c1a, pointer_traits_6097, pointer_traits_616d,
    pointer_traits_62cd, pointer_traits_651d, pointer_traits_65be, pointer_traits_65db, pointer_traits_66c4,
    pointer_traits_6d06, pointer_traits_6d72, pointer_traits_7886, pointer_traits_792a, pointer_traits_795a,
    pointer_traits_7a6f, pointer_traits_7b58, pointer_traits_7c1a, pointer_traits_81e5, pointer_traits_8898,
    pointer_traits_8bfa, pointer_traits_8c7c, pointer_traits_8f97, pointer_traits_923f, pointer_traits_92e2,
    pointer_traits_93c0, pointer_traits_9604, pointer_traits_9621, pointer_traits_9704, pointer_traits_9946,
    pointer_traits_9e1c, pointer_traits_a319, pointer_traits_a3e1, pointer_traits_a694, pointer_traits_a6f7,
    pointer_traits_a73a, pointer_traits_a7b0, pointer_traits_b268, pointer_traits_b336, pointer_traits_b455,
    pointer_traits_b754, pointer_traits_b77b, pointer_traits_b830, pointer_traits_baae, pointer_traits_bae2,
    pointer_traits_be7a, pointer_traits_c405, pointer_traits_c4eb, pointer_traits_c9c7, pointer_traits_cbdf,
    pointer_traits_cd44, pointer_traits_const_pair_const_i32_i32_ptr, pointer_traits_const_pair_const_u32_State_ptr,
    pointer_traits_const_pair_const_u32_u32_ptr, pointer_traits_const_pair_const_usize_u32_ptr,
    pointer_traits_const_pair_const_usize_usize_ptr, pointer_traits_d782, pointer_traits_da9d, pointer_traits_dbc4,
    pointer_traits_dcc6, pointer_traits_dfea, pointer_traits_e074, pointer_traits_e326, pointer_traits_e4ce,
    pointer_traits_e541, pointer_traits_ee9a, pointer_traits_f002, pointer_traits_f43b, pointer_traits_f713,
    pointer_traits_f71e, pointer_traits_f85e, pointer_traits_f8ca, pointer_traits_fa3b, pointer_traits_fb16,
    pointer_traits_fffc, pointer_traits_pair_const_Builtin_u32_ptr, pointer_traits_pair_const_Node_ptr_bool_ptr,
    pointer_traits_pair_const_Node_ptr_i32_ptr, pointer_traits_pair_const_OpIndex_BaseData_ptr,
    pointer_traits_pair_const_Scope_ptr_i32_ptr, pointer_traits_pair_const_i32_Handle_Object_ptr,
    pointer_traits_pair_const_i32_ScriptData_ptr, pointer_traits_pair_const_i32_String16_ptr,
    pointer_traits_pair_const_i32_V8DebuggerId_ptr, pointer_traits_pair_const_i32_Variable_ptr,
    pointer_traits_pair_const_i32_set_Builtin_ptr, pointer_traits_pair_const_i32_usize_ptr,
    pointer_traits_pair_const_i32_vector_i32_ptr, pointer_traits_pair_const_string_i32_ptr,
    pointer_traits_pair_const_u32_State_ptr, pointer_traits_pair_const_u32_u32_ptr,
    pointer_traits_pair_const_u32_usize_ptr_ptr, pointer_traits_pair_const_usize_u32_ptr,
    pointer_traits_pair_const_usize_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_4834, unique_ptr_AsyncCompileJob, unique_ptr_BytecodeSequenceNode, unique_ptr_DebugSideTable,
    unique_ptr_Global_Script, unique_ptr_IsolateInfo, unique_ptr_NativeModuleInfo, unique_ptr_PageMemoryRegion,
    unique_ptr_Sample, unique_ptr_TypedSlots, unique_ptr_Value, unique_ptr_b4f2,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_3228_b3228, __Cr_pair_const_OpIndex_BaseData_6c8c3, __Cr_pair_const_void_ptr_usize_3db30,
    __Cr_pair_const_void_ptr_usize_ee42e, pair_010b, pair_01e1, pair_0776, pair_0a11, pair_0cf4, pair_0e2b, pair_159c,
    pair_1640, pair_1c35, pair_1db8, pair_2018, pair_214f, pair_2390, pair_23c3, pair_24f3, pair_2c12, pair_2cea,
    pair_2f1f, pair_3344, pair_3543, pair_3980, pair_399f, pair_3afd, pair_3c89, pair_3d0e, pair_3fd4, pair_404f,
    pair_4263, pair_42ca, pair_454e, pair_46cf, pair_4701, pair_4a63, pair_4b1c, pair_4b6f, pair_4cb6, pair_4d9e,
    pair_4e26, pair_52da, pair_5493, pair_54ef, pair_56cd, pair_5713, pair_58a8, pair_58c7, pair_5c6c, pair_5d90,
    pair_5f31, pair_6185, pair_66e0, pair_694a, pair_6c8f, pair_6cf0, pair_70af, pair_71a7, pair_753a, pair_7640,
    pair_7718, pair_7c56, pair_7e8a, pair_7f51, pair_8165, pair_82de, pair_8a5b, pair_8c02, pair_8dfa, pair_8f31,
    pair_90a3, pair_90cb, pair_9265, pair_985d, pair_9e1e, pair_Handle_String__Handle_Cell, pair_NativeModule_ptr_039e,
    pair_Tagged_Map_JSObjectFieldStats, pair_ThreadId_66c4, pair_a004, pair_a0e8, pair_a167, pair_a286, pair_a2ea,
    pair_a4c2, pair_a696, pair_a81a, pair_aba8, pair_b12d, pair_b3e6, pair_b434, pair_b4d4, pair_c629, pair_c714,
    pair_c7e2, pair_c823, pair_c835, pair_c8a1, pair_c9b4, pair_cad7, pair_cd0e, pair_ced9, pair_cfb2,
    pair_const_BasicBlock_ptr_Block_ptr, pair_const_Block_ptr_IterationCount, pair_const_Block_ptr_LoopInfo,
    pair_const_Builtin_CallProbabilities, pair_const_Builtin_CallProbability, pair_const_Builtin_Cluster_ptr,
    pair_const_Builtin_c3f5, pair_const_Builtin_u32, pair_const_Bytecode_0f59, pair_const_DeoptFrame_ptr_i32,
    pair_const_Handle_HeapObject_usize, pair_const_JSDispatchHandle_u32, pair_const_LoadOp_ptr_b329,
    pair_const_MutablePage_ptr_isize, pair_const_NodeBase_ptr_OpIndex, pair_const_Node_ptr_bool,
    pair_const_Node_ptr_e8ba, pair_const_Node_ptr_i32, pair_const_OpIndex_99ac, pair_const_OpIndex_PackNode_ptr,
    pair_const_OpIndex_ValueType, pair_const_OpIndex_dd4e, pair_const_RpoNumber_2ac4, pair_const_Sample_ptr_aadb,
    pair_const_Scope_ptr_i32, pair_const_String16_011b, pair_const_String16_041c, pair_const_String16_50e4,
    pair_const_String16_7018, pair_const_String16_unique_ptr_Value, pair_const_String16_unordered_set_i32,
    pair_const_String16_vector_i32, pair_const_Tagged_Map_7408, pair_const_ThreadId_3104,
    pair_const_V8RuntimeAgentImpl_ptr_i32, pair_const_VirtualObject_ptr_i32, pair_const_i32_3936, pair_const_i32_3b35,
    pair_const_i32_534b, pair_const_i32_5d17, pair_const_i32_6dc7, pair_const_i32_71f1, pair_const_i32_8970,
    pair_const_i32_Constant, pair_const_i32_Global_Value, pair_const_i32_Handle_Object,
    pair_const_i32_Handle_ScopeInfo, pair_const_i32_Node_ptr, pair_const_i32_ProfileStackTrace,
    pair_const_i32_ScheduleGraphNode_ptr, pair_const_i32_ScriptData, pair_const_i32_SmallVector_i32_32,
    pair_const_i32_String16, pair_const_i32_Tagged_ScopeInfo, pair_const_i32_V8DebuggerId, pair_const_i32_Variable,
    pair_const_i32_de31, pair_const_i32_ee60, pair_const_i32_f71e, pair_const_i32_i32, pair_const_i32_set_Builtin,
    pair_const_i32_usize, pair_const_i32_vector_Sampler_ptr, pair_const_i32_vector_i32, pair_const_isize_Node_ptr,
    pair_const_pair_i32_i32_i32, pair_const_pair_i32_i8_Node_ptr, pair_const_pair_isize_i8_Node_ptr,
    pair_const_string_Builtin, pair_const_string_InstanceType, pair_const_string_i32,
    pair_const_string_vector_Flag_ptr, pair_const_u32_47c0, pair_const_u32_BranchHint, pair_const_u32_BranchHintMap,
    pair_const_u32_FunctionTypeFeedback, pair_const_u32_State, pair_const_u32_VirtualObject_ptr, pair_const_u32_acfb,
    pair_const_u32_u32, pair_const_u32_usize_ptr, pair_const_u32_vector_u32, pair_const_usize_418c,
    pair_const_usize_Cancelable_ptr, pair_const_usize_Global_Context, pair_const_usize_const_u16_ptr,
    pair_const_usize_const_u8_ptr, pair_const_usize_u32, pair_const_usize_unique_ptr_i8_array,
    pair_const_usize_vector_usize, pair_const_usize_void_ptr, pair_const_void_ptr_43a2, pair_const_void_ptr_6be0,
    pair_const_void_ptr_c98d, pair_const_void_ptr_void_ptr_ptr, pair_d0f6, pair_d8d8, pair_d901, pair_d998, pair_da9b,
    pair_df50, pair_e380, pair_e776, pair_e785, pair_e8fa, pair_ea53, pair_eabb, pair_ef73, pair_f1e5, pair_f37d,
    pair_f3ab, pair_f592, pair_f726, pair_f7aa, pair_i32_4fab, pair_i32_7c1b, pair_i32_V8DebuggerId, pair_i32_i8,
    pair_isize_i8, pair_u32_State, pair_u32_VirtualObject_ptr, pair_u32_u32, pair_usize_unique_ptr_i8_array,
};
use crate::src::copies::lib::__utility::swap::{swap_equal_to_NativeModule_ptr, swap_hash_NativeModule_ptr};
use crate::src::copies::lib::__vector::vector::{
    ProfileStackTrace, vector_Flag_ptr, vector_GeneratorSplitEdge, vector_Sampler_ptr, vector_WasmCode_ptr,
    vector_WeakScriptHandle, vector_const_NodeBase_ptr, vector_i32, vector_pair_i32_i32, vector_pair_usize_usize,
    vector_u32,
};
use crate::src::copies::lib::map::map_i32_V8InspectorSessionImpl_ptr;
use crate::src::copies::lib::set::set_Builtin;
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_5cfdd,
    __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_515fb, __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e,
    __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e, __Cr_tuple_usize_ref_25bb7, forward_as_tuple_15f0,
    forward_as_tuple_AsyncCompileJob_ptr_ref, forward_as_tuple_Builtin_ref, forward_as_tuple_Bytecode_ref,
    forward_as_tuple_CodeEntryAndPosition, forward_as_tuple_DeoptFrame_ptr_ref, forward_as_tuple_Handle_HeapObject_ref,
    forward_as_tuple_ImportWrapperCacheKey_ref, forward_as_tuple_InstanceType, forward_as_tuple_InstanceType_ref,
    forward_as_tuple_Isolate_ptr, forward_as_tuple_JSDispatchHandle_ref, forward_as_tuple_LoadOp_ptr_ref,
    forward_as_tuple_MemoryChunk_ptr_ref, forward_as_tuple_MutablePage_ptr, forward_as_tuple_MutablePage_ptr_ref,
    forward_as_tuple_NativeModule_ptr, forward_as_tuple_NativeModule_ptr_ref, forward_as_tuple_NodeBase_ptr_ref,
    forward_as_tuple_Node_ptr_ref, forward_as_tuple_OpIndex, forward_as_tuple_OpIndex_ref,
    forward_as_tuple_Simd128ReplaceLaneOp_ptr_ref, forward_as_tuple_StackEntryWrapperCacheKey_ref,
    forward_as_tuple_String16, forward_as_tuple_String16_ref, forward_as_tuple_V8DebuggerAgentImpl_ptr_ref,
    forward_as_tuple_V8RuntimeAgentImpl_ptr_ref, forward_as_tuple_VirtualObject_ptr_ref,
    forward_as_tuple_WasmCode_ptr_ref, forward_as_tuple_const_DeoptFrame_ptr, forward_as_tuple_i32,
    forward_as_tuple_isize_ref, forward_as_tuple_pair_i32_i32, forward_as_tuple_pair_i32_i8_ref,
    forward_as_tuple_pair_isize_i8_ref, forward_as_tuple_string_ref, forward_as_tuple_tuple_ValueNode_ptr_i32_ref,
    forward_as_tuple_u32, forward_as_tuple_u32_ref, forward_as_tuple_void_ptr_ref, tuple_Isolate_ptr_ref_f986,
    tuple_ValueNode_ptr_i32,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::execution::isolate::{Isolate, Isolate_ThreadDataTable_Hasher};
use crate::src::handles::handles::{
    DirectHandle_Module, DirectHandle_String_, Handle_FixedUInt16Array, Handle_HeapObject, Handle_HeapObject_equal_to,
    Handle_HeapObject_hash, Handle_Module, Handle_Object, Handle_ScopeInfo, Handle_String_,
};
use crate::src::heap::base_page::{BasePage, hash_BasePage_ptr};
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::marking_worklist::MarkingWorklists_ContextHash;
use crate::src::heap::memory_chunk::{MemoryChunk, hash_MemoryChunk_ptr};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::{String16, hash_String16};
use crate::src::inspector::v8_debugger::{
    V8Debugger_CachedStackFrameKey, V8Debugger_CachedStackFrameKey_Equal, V8Debugger_CachedStackFrameKey_Hash,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, ValueNode, VirtualObject};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::module::{ModuleHandleEqual, ModuleHandleHash};
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash};
use crate::src::objects::tagged::{
    Tagged_EphemeronHashTable, Tagged_HeapObject, Tagged_JSPrototype, Tagged_Map, Tagged_Object, Tagged_ScopeInfo,
    Tagged_Script,
};
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNode_Equals, ProfileNode_Hasher};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::references::SerializerReference;
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
use crate::src::tasks::cancelable_task::Cancelable;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::module_compiler::AsyncCompileJob;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugInfoImpl_PerIsolateDebugData;
use crate::src::wasm::wasm_engine::{WasmEngine_IsolateInfo_CodeToLogPerModule, WasmGCForegroundTask};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_module::FunctionTypeFeedback;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
use crate::src::zone::zone_allocator::{
    ZoneAllocator_0afe, ZoneAllocator_292a, ZoneAllocator_2d93, ZoneAllocator_3298, ZoneAllocator_3b55,
    ZoneAllocator_42b5, ZoneAllocator_4e02, ZoneAllocator_5891, ZoneAllocator_5c1b, ZoneAllocator_6171,
    ZoneAllocator_6a00, ZoneAllocator_747b, ZoneAllocator_7777, ZoneAllocator_7d2d, ZoneAllocator_8101,
    ZoneAllocator_819b, ZoneAllocator_85a7, ZoneAllocator_a316, ZoneAllocator_b000, ZoneAllocator_d443,
    ZoneAllocator_da50, ZoneAllocator_e4eb, ZoneAllocator_f9ef, ZoneAllocator_pair_const_Block_ptr_LoopInfo,
    ZoneAllocator_pair_const_NodeBase_ptr_OpIndex, ZoneAllocator_pair_const_Node_ptr_bool,
    ZoneAllocator_pair_const_Node_ptr_i32, ZoneAllocator_pair_const_OpIndex_PackNode_ptr,
    ZoneAllocator_pair_const_OpIndex_ValueType, ZoneAllocator_pair_const_i32_Constant,
    ZoneAllocator_pair_const_i32_Node_ptr, ZoneAllocator_pair_const_i32_Variable,
    ZoneAllocator_pair_const_isize_Node_ptr, ZoneAllocator_pair_const_pair_i32_i8_Node_ptr,
    ZoneAllocator_pair_const_u32_State, ZoneAllocator_pair_const_u32_VirtualObject_ptr,
    ZoneAllocator_pair_const_u32_i32, internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f,
};
use crate::src::zone::zone_containers::{
    ZoneUnorderedSet_InlinedAllocation_ptr, ZoneVector_PackNode_ptr, ZoneVector_ShufflePackNode_ptr,
    internal_ZoneVector_Node_ptr_45226,
};
use crate::src::zone::zone_list::ZoneList_CharacterRange;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_Block_ptr_4467 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_Block_ptr_9a24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_LoadOp_ptr_5ce4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_6aa1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_7fa9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_80c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_e928 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_8870 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_fc2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_7e08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_fba8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_78af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_0900 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_136c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_void_ptr_31c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_void_ptr_f0dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_void_ptr_9143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_9ee1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_59a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_102b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_9a8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_8b7c {
    pub _empty: u8,
}

impl __unordered_map_hasher_i32_8b7c {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        hash_i32::__Cr_op_assign_hash_i32_ref_c5c71(this as *mut hash_i32, *(&raw mut p1 as *mut hash_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_30c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_8475 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_ca5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_29ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_622a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_422f {
    pub _empty: u8,
}

impl __unordered_map_hasher_i32_422f {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        hash_i32::__Cr_op_assign_hash_i32_ref_c5c71(this as *mut hash_i32, *(&raw mut p1 as *mut hash_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_f9bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_963c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_fb37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_5ad8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_91e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_0654 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_35a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_0767 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_a838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_cf48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_2a9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_ac80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_2e91 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_39ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_5fbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_4116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_9a5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_i32_95f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_isize_bd83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_pair_i32_i8_2d76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_pair_i32_i32_50b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_pair_isize_i8_45d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_39bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_984e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_ea1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_9185 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_bce2 {
    pub _empty: u8,
}

impl __unordered_map_hasher_bce2 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_1db8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_8a22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_1c58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_d6cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_3dfb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_e3c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_3383 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_5b1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_19d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_d650 {
    pub _empty: u8,
}

impl __unordered_map_hasher_u32_d650 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        hash_u32::op_assign(this as *mut hash_u32, *(&raw mut p1 as *mut hash_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_86d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_394c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_7de8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_187f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_e301 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_77d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_be45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_0723 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_29c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_60cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_f6c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_JSDispatchHandle_3688 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_ThreadId_2772 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_BasePage_ptr_0b81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Builtin_4ae3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Builtin_a018 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Builtin_857e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Builtin_fd0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Builtin_7d93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_1da8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_d07f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Handle_Module_341d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Handle_String__a265 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_InstanceType_1afb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Isolate_ptr_87ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Isolate_ptr_1f5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Isolate_ptr_0507 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Isolate_ptr_6c10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_MemoryChunk_ptr_7cc8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_MutablePage_ptr_b714 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_MutablePage_ptr_3bad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Sample_ptr_12c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Scope_ptr_444e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_FunctionSig_6a15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_f02d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_e8fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_ad6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_2c35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_c9dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Tagged_Map_ea88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_FeedbackSource_a10a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_FrameStateInput_64b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Node_ptr_965e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Node_ptr_9d70 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Node_ptr_db87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_6537 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_RpoNumber_d1d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_OpIndex_8716 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_OpIndex_26e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_OpIndex_8a9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_OpIndex_8a5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_OpIndex_a30a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_25ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_eef7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_ValueNode_ptr_e8c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Bytecode_f19c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_6eb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_6f92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_NativeModule_ptr_bccf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_NativeModule_ptr_a311 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_NativeModule_ptr_59dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_NativeModule_ptr_26f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_706e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_06fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_942c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_96fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_e2f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_f84a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_cf84 {
    pub _empty: u8,
}

impl __unordered_map_hasher_String16_cf84 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_String16_31cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_a418 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_1863 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_e54a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_void_ptr_3189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_void_ptr_f2fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_void_ptr_b843 {
    pub _empty: u8,
}

impl __unordered_map_hasher_7fa9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_80c7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_e928 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_fc2a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_7e08 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_78af {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_0900 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_136c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_void_ptr_31c9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_void_ptr_f0dd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_void_ptr_9143 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_9ee1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_59a3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_102b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_9a8e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_8b7c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_30c1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_8475 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_ca5f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_29ff {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_622a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_422f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_f9bc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_963c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_fb37 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_5ad8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_91e3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_35a8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_0767 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_a838 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_cf48 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_2a9e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_9a5e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_95f9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_pair_i32_i32_50b4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_39bf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_984e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_ea1f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_9185 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_8a22 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_1c58 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_d6cc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_3dfb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_d650 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_86d8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_394c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_7de8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_187f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_e301 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_77d7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_be45 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_0723 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_29c0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_60cd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_f6c2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_JSDispatchHandle_3688 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_ThreadId_2772 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_BasePage_ptr_0b81 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Builtin_4ae3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Builtin_a018 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Builtin_857e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Builtin_fd0d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Builtin_7d93 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_1da8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_d07f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_InstanceType_1afb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Isolate_ptr_87ac {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Isolate_ptr_1f5f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Isolate_ptr_0507 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Isolate_ptr_6c10 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_MemoryChunk_ptr_7cc8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_MutablePage_ptr_b714 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_MutablePage_ptr_3bad {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Sample_ptr_12c1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Scope_ptr_444e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_f02d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_e8fb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_ad6b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_2c35 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_c9dc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Tagged_Map_ea88 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_ValueNode_ptr_e8c7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Bytecode_f19c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_6eb7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_6f92 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_NativeModule_ptr_bccf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_NativeModule_ptr_a311 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_NativeModule_ptr_59dc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_NativeModule_ptr_26f3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_706e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_06fd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_942c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_96fc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_e2f0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_f84a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_cf84 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_String16_31cf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_a418 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_1863 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_e54a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_void_ptr_3189 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_void_ptr_f2fa {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_void_ptr_b843 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_Block_ptr_4467 {
    #[inline]
    pub unsafe fn new(__h: hash_const_Block_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_Block_ptr_9a24 {
    #[inline]
    pub unsafe fn new(__h: hash_const_Block_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_LoadOp_ptr_5ce4 {
    #[inline]
    pub unsafe fn new(__h: hash_const_LoadOp_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_6aa1 {
    #[inline]
    pub unsafe fn new(__h: hash_const_Simd128ReplaceLaneOp_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_8870 {
    #[inline]
    pub unsafe fn new(__h: hash_const_BasicBlock_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_fba8 {
    #[inline]
    pub unsafe fn new(__h: hash_const_NodeBase_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_0654 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_ac80 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_2e91 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_39ed {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_5fbc {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_i32_4116 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_isize_bd83 {
    #[inline]
    pub unsafe fn new(__h: hash_isize) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_pair_i32_i8_2d76 {
    #[inline]
    pub unsafe fn new(__h: hash_pair_i32_i8) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_pair_isize_i8_45d8 {
    #[inline]
    pub unsafe fn new(__h: hash_pair_isize_i8) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_bce2 {
    #[inline]
    pub unsafe fn new(__h: hash_tuple_ValueNode_ptr_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_1db8 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_e3c2 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_3383 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_5b1f {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_19d2 {
    #[inline]
    pub unsafe fn new(__h: crate::src::copies::base::hashing::hash_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Handle_Module_341d {
    #[inline]
    pub unsafe fn new(__h: ModuleHandleHash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Handle_String__a265 {
    #[inline]
    pub unsafe fn new(__h: StringHandleHash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_FunctionSig_6a15 {
    #[inline]
    pub unsafe fn new(__h: hash_FunctionSig) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_FeedbackSource_a10a {
    #[inline]
    pub unsafe fn new(__h: FeedbackSource_Hash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_FrameStateInput_64b4 {
    #[inline]
    pub unsafe fn new(__h: InstructionSelector_FrameStateInput_Hash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Node_ptr_965e {
    #[inline]
    pub unsafe fn new(__h: hash_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Node_ptr_9d70 {
    #[inline]
    pub unsafe fn new(__h: hash_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Node_ptr_db87 {
    #[inline]
    pub unsafe fn new(__h: hash_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_6537 {
    #[inline]
    pub unsafe fn new(__h: PropertyAccessTarget_Hash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_RpoNumber_d1d5 {
    #[inline]
    pub unsafe fn new(__h: GapJumpRecord_RpoNumberHash) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_OpIndex_8716 {
    #[inline]
    pub unsafe fn new(__h: hash_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_OpIndex_26e2 {
    #[inline]
    pub unsafe fn new(__h: hash_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_OpIndex_8a9a {
    #[inline]
    pub unsafe fn new(__h: hash_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_OpIndex_8a5a {
    #[inline]
    pub unsafe fn new(__h: hash_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_OpIndex_a30a {
    #[inline]
    pub unsafe fn new(__h: hash_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_25ee {
    #[inline]
    pub unsafe fn new(__h: hash_WasmMemoryAddress) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_eef7 {
    #[inline]
    pub unsafe fn new(__h: hash_InlinedAllocation_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_0900 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_c9b4) -> usize {
        (*(&raw mut self as *const hash_const_WasmCode_ptr)).call(__x.first)
    }
}

impl __unordered_map_hasher_u32_8a22 {
    #[inline]
    pub unsafe fn call_pair_const_u32_vector_u32_ref(mut self, __x: *const pair_const_u32_vector_u32) -> usize {
        (*(&raw mut self as *const __hash_impl_u32)).call((*__x).first)
    }
}

impl __unordered_map_hasher_u32_d6cc {
    #[inline]
    pub unsafe fn call_pair_const_u32_usize_ptr_ref(mut self, __x: pair_const_u32_usize_ptr) -> usize {
        (*(&raw mut self as *const __hash_impl_u32)).call(__x.first)
    }
}

impl __unordered_map_hasher_Isolate_ptr_1f5f {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_58c7) -> usize {
        (*(&raw mut self as *const hash_Isolate_ptr)).call(__x.first)
    }
}

impl __unordered_map_hasher_c9dc {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_1c35) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize((*__x).first.base))
    }
}

impl __unordered_map_hasher_OpIndex_8a9a {
    #[inline]
    pub unsafe fn call_pair_const_OpIndex_PackNode_ptr_ref(mut self, __x: pair_const_OpIndex_PackNode_ptr) -> usize {
        (*(&raw mut self as *const hash_OpIndex)).call(__x.first)
    }
}

impl __unordered_map_hasher_const_Block_ptr_4467 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Block) -> usize {
        (*(&raw mut self as *const hash_const_Block_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_Block_ptr_9a24 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Block) -> usize {
        (*(&raw mut self as *const hash_const_Block_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_LoadOp_ptr_5ce4 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const LoadOp) -> usize {
        (*(&raw mut self as *const hash_const_LoadOp_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_6aa1 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Simd128ReplaceLaneOp) -> usize {
        (*(&raw mut self as *const hash_const_Simd128ReplaceLaneOp_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_7fa9 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const BasicBlock) -> usize {
        (*(&raw mut self as *const crate::src::copies::lib::__functional::hash::hash_const_BasicBlock_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_80c7 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const BasicBlock) -> usize {
        (*(&raw mut self as *const crate::src::copies::lib::__functional::hash::hash_const_BasicBlock_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_e928 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const BasicBlock) -> usize {
        (*(&raw mut self as *const crate::src::copies::lib::__functional::hash::hash_const_BasicBlock_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_8870 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const BasicBlock) -> usize {
        (*(&raw mut self as *const hash_const_BasicBlock_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_fc2a {
    #[inline]
    pub unsafe fn call(mut self, __x: *const DeoptFrame) -> usize {
        (*(&raw mut self as *const hash_const_DeoptFrame_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_7e08 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const NodeBase) -> usize {
        (*(&raw mut self as *const crate::src::copies::lib::__functional::hash::hash_const_NodeBase_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_fba8 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const NodeBase) -> usize {
        (*(&raw mut self as *const hash_const_NodeBase_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_78af {
    #[inline]
    pub unsafe fn call(mut self, __x: *const VirtualObject) -> usize {
        (*(&raw mut self as *const hash_const_VirtualObject_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_0900 {
    #[inline]
    pub unsafe fn call_WasmCode_ptr_ref(mut self, __x: *const WasmCode) -> usize {
        (*(&raw mut self as *const hash_const_WasmCode_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_136c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const WasmCode) -> usize {
        (*(&raw mut self as *const hash_const_WasmCode_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_void_ptr_31c9 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const rt::c_void) -> usize {
        (*(&raw mut self as *const hash_const_void_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_void_ptr_f0dd {
    #[inline]
    pub unsafe fn call(mut self, __x: *const rt::c_void) -> usize {
        (*(&raw mut self as *const hash_const_void_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_void_ptr_9143 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const rt::c_void) -> usize {
        (*(&raw mut self as *const hash_const_void_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_9ee1 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut PageMemoryRegion) -> usize {
        (*(&raw mut self as *const hash_PageMemoryRegion_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_i32_59a3 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_102b {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_9a8e {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_8b7c {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_30c1 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_8475 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_ca5f {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_29ff {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_622a {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_422f {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_f9bc {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_963c {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_fb37 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_5ad8 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_91e3 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_0654 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_35a8 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_0767 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_a838 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_cf48 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_2a9e {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_ac80 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_2e91 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_39ed {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_5fbc {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_4116 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_i32)).call(__x)
    }
}

impl __unordered_map_hasher_i32_9a5e {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_i32_95f9 {
    #[inline]
    pub unsafe fn call(mut self, __x: i32) -> usize { (*(&raw mut self as *const __hash_impl_i32)).call(__x) }
}

impl __unordered_map_hasher_isize_bd83 {
    #[inline]
    pub unsafe fn call(mut self, __x: isize) -> usize { (*(&raw mut self as *const hash_isize)).call(__x) }
}

impl __unordered_map_hasher_pair_i32_i8_2d76 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_i32_i8) -> usize {
        (*(&raw mut self as *const hash_pair_i32_i8)).call(__x)
    }
}

impl __unordered_map_hasher_pair_i32_i32_50b4 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_i32_i32) -> usize {
        (*(&raw mut self as *const hash_pair_i32_i32)).call(__x)
    }
}

impl __unordered_map_hasher_pair_isize_i8_45d8 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_isize_i8) -> usize {
        (*(&raw mut self as *const hash_pair_isize_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_39bf {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_984e {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_ea1f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_9185 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_bce2 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const tuple_ValueNode_ptr_i32) -> usize {
        (*(&raw mut self as *const hash_tuple_ValueNode_ptr_i32)).call(__x)
    }
}

impl __unordered_map_hasher_u32_8a22 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_1c58 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_d6cc {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_3dfb {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_e3c2 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_u32)).call(__x)
    }
}

impl __unordered_map_hasher_u32_3383 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_u32)).call(__x)
    }
}

impl __unordered_map_hasher_u32_5b1f {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_u32)).call(__x)
    }
}

impl __unordered_map_hasher_u32_19d2 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize {
        (*(&raw mut self as *const crate::src::copies::base::hashing::hash_u32)).call(__x)
    }
}

impl __unordered_map_hasher_u32_d650 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_86d8 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_usize_394c {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_7de8 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_187f {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_e301 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_77d7 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_be45 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_0723 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const MarkingWorklists_ContextHash)).call(__x)
    }
}

impl __unordered_map_hasher_usize_29c0 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_60cd {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_usize_f6c2 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_JSDispatchHandle_3688 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const JSDispatchHandle) -> usize {
        (*(&raw mut self as *const hash_JSDispatchHandle)).call(__x)
    }
}

impl __unordered_map_hasher_ThreadId_2772 {
    #[inline]
    pub unsafe fn call(mut self, __x: ThreadId) -> usize {
        (*(&raw mut self as *const Isolate_ThreadDataTable_Hasher)).call(__x)
    }
}

impl __unordered_map_hasher_BasePage_ptr_0b81 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut BasePage) -> usize {
        (*(&raw mut self as *const hash_BasePage_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_Builtin_4ae3 {
    #[inline]
    pub unsafe fn call(mut self, __x: Builtin) -> usize { (*(&raw mut self as *const __hash_impl_Builtin)).call(__x) }
}

impl __unordered_map_hasher_Builtin_a018 {
    #[inline]
    pub unsafe fn call(mut self, __x: Builtin) -> usize { (*(&raw mut self as *const __hash_impl_Builtin)).call(__x) }
}

impl __unordered_map_hasher_Builtin_857e {
    #[inline]
    pub unsafe fn call(mut self, __x: Builtin) -> usize { (*(&raw mut self as *const __hash_impl_Builtin)).call(__x) }
}

impl __unordered_map_hasher_Builtin_fd0d {
    #[inline]
    pub unsafe fn call(mut self, __x: Builtin) -> usize { (*(&raw mut self as *const __hash_impl_Builtin)).call(__x) }
}

impl __unordered_map_hasher_Builtin_7d93 {
    #[inline]
    pub unsafe fn call(mut self, __x: Builtin) -> usize { (*(&raw mut self as *const __hash_impl_Builtin)).call(__x) }
}

impl __unordered_map_hasher_1da8 {
    #[inline]
    pub unsafe fn call(mut self, __x: CodeEntryAndPosition) -> usize {
        (*(&raw mut self as *const ProfileNode_Hasher)).call(__x)
    }
}

impl __unordered_map_hasher_d07f {
    #[inline]
    pub unsafe fn call(mut self, __x: Handle_HeapObject) -> usize {
        (*(&raw mut self as *const Handle_HeapObject_hash)).call(__x)
    }
}

impl __unordered_map_hasher_Handle_Module_341d {
    #[inline]
    pub unsafe fn call(mut self, __x: Handle_Module) -> usize {
        (*(&raw mut self as *const ModuleHandleHash)).call(DirectHandle_Module::new_Module(__x))
    }
}

impl __unordered_map_hasher_Handle_String__a265 {
    #[inline]
    pub unsafe fn call(mut self, __x: Handle_String_) -> usize {
        (*(&raw mut self as *const StringHandleHash)).call(DirectHandle_String_::new_String_(__x))
    }
}

impl __unordered_map_hasher_InstanceType_1afb {
    #[inline]
    pub unsafe fn call(mut self, __x: InstanceType) -> usize {
        (*(&raw mut self as *const __hash_impl_InstanceType)).call(__x)
    }
}

impl __unordered_map_hasher_Isolate_ptr_87ac {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Isolate) -> usize { (*(&raw mut self as *const hash_Isolate_ptr)).call(__x) }
}

impl __unordered_map_hasher_Isolate_ptr_1f5f {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref(mut self, __x: *mut Isolate) -> usize {
        (*(&raw mut self as *const hash_Isolate_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_Isolate_ptr_0507 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Isolate) -> usize { (*(&raw mut self as *const hash_Isolate_ptr)).call(__x) }
}

impl __unordered_map_hasher_Isolate_ptr_6c10 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Isolate) -> usize { (*(&raw mut self as *const hash_Isolate_ptr)).call(__x) }
}

impl __unordered_map_hasher_MemoryChunk_ptr_7cc8 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut MemoryChunk) -> usize {
        (*(&raw mut self as *const hash_MemoryChunk_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_MutablePage_ptr_b714 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut MutablePage) -> usize {
        (*(&raw mut self as *const hash_BasePage_ptr)).call(__x as *mut BasePage)
    }
}

impl __unordered_map_hasher_MutablePage_ptr_3bad {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut MutablePage) -> usize {
        (*(&raw mut self as *const hash_BasePage_ptr)).call(__x as *mut BasePage)
    }
}

impl __unordered_map_hasher_Sample_ptr_12c1 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut SamplingHeapProfiler_Sample) -> usize {
        (*(&raw mut self as *const hash_Sample_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_Scope_ptr_444e {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Scope) -> usize { (*(&raw mut self as *const hash_Scope_ptr)).call(__x) }
}

impl __unordered_map_hasher_FunctionSig_6a15 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const FunctionSig) -> usize {
        (*(&raw mut self as *const hash_FunctionSig)).call(__x)
    }
}

impl __unordered_map_hasher_f02d {
    #[inline]
    pub unsafe fn call(mut self, __x: Tagged_EphemeronHashTable) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base.base))
    }
}

impl __unordered_map_hasher_e8fb {
    #[inline]
    pub unsafe fn call(mut self, __x: Tagged_HeapObject) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base))
    }
}

impl __unordered_map_hasher_ad6b {
    #[inline]
    pub unsafe fn call(mut self, __x: Tagged_HeapObject) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base))
    }
}

impl __unordered_map_hasher_2c35 {
    #[inline]
    pub unsafe fn call(mut self, __x: Tagged_HeapObject) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base))
    }
}

impl __unordered_map_hasher_c9dc {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ref(mut self, __x: Tagged_HeapObject) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base))
    }
}

impl __unordered_map_hasher_Tagged_Map_ea88 {
    #[inline]
    pub unsafe fn call(mut self, __x: Tagged_Map) -> usize {
        (*(&raw mut self as *const Object_Hasher)).call(Tagged_Object::new_TaggedImpl_1_usize(__x.base.base))
    }
}

impl __unordered_map_hasher_FeedbackSource_a10a {
    #[inline]
    pub unsafe fn call(mut self, __x: *const FeedbackSource) -> usize {
        (*(&raw mut self as *const FeedbackSource_Hash)).call(__x)
    }
}

impl __unordered_map_hasher_Node_ptr_965e {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Node) -> usize { (*(&raw mut self as *const hash_Node_ptr)).call(__x) }
}

impl __unordered_map_hasher_Node_ptr_9d70 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Node) -> usize { (*(&raw mut self as *const hash_Node_ptr)).call(__x) }
}

impl __unordered_map_hasher_Node_ptr_db87 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Node) -> usize { (*(&raw mut self as *const hash_Node_ptr)).call(__x) }
}

impl __unordered_map_hasher_6537 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const PropertyAccessTarget) -> usize {
        (*(&raw mut self as *const PropertyAccessTarget_Hash)).call(__x)
    }
}

impl __unordered_map_hasher_RpoNumber_d1d5 {
    #[inline]
    pub unsafe fn call(mut self, __x: RpoNumber) -> usize {
        (*(&raw mut self as *const GapJumpRecord_RpoNumberHash)).call(__x)
    }
}

impl __unordered_map_hasher_OpIndex_8716 {
    #[inline]
    pub unsafe fn call(mut self, __x: OpIndex) -> usize { (*(&raw mut self as *const hash_OpIndex)).call(__x) }
}

impl __unordered_map_hasher_OpIndex_26e2 {
    #[inline]
    pub unsafe fn call(mut self, __x: OpIndex) -> usize { (*(&raw mut self as *const hash_OpIndex)).call(__x) }
}

impl __unordered_map_hasher_OpIndex_8a9a {
    #[inline]
    pub unsafe fn call(mut self, __x: OpIndex) -> usize { (*(&raw mut self as *const hash_OpIndex)).call(__x) }
}

impl __unordered_map_hasher_OpIndex_8a5a {
    #[inline]
    pub unsafe fn call(mut self, __x: OpIndex) -> usize { (*(&raw mut self as *const hash_OpIndex)).call(__x) }
}

impl __unordered_map_hasher_OpIndex_a30a {
    #[inline]
    pub unsafe fn call(mut self, __x: OpIndex) -> usize { (*(&raw mut self as *const hash_OpIndex)).call(__x) }
}

impl __unordered_map_hasher_25ee {
    #[inline]
    pub unsafe fn call(mut self, __x: *const WasmMemoryAddress) -> usize {
        (*(&raw mut self as *const hash_WasmMemoryAddress)).call(__x)
    }
}

impl __unordered_map_hasher_eef7 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut InlinedAllocation) -> usize {
        (*(&raw mut self as *const hash_InlinedAllocation_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_ValueNode_ptr_e8c7 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut ValueNode) -> usize {
        (*(&raw mut self as *const hash_ValueNode_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_Bytecode_f19c {
    #[inline]
    pub unsafe fn call(mut self, __x: Bytecode) -> usize { (*(&raw mut self as *const __hash_impl_Bytecode)).call(__x) }
}

impl __unordered_map_hasher_6eb7 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut AsyncCompileJob) -> usize {
        (*(&raw mut self as *const hash_AsyncCompileJob_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_6f92 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const ImportWrapperCacheKey) -> usize {
        (*(&raw mut self as *const ImportWrapperCacheKey_Hash)).call(__x)
    }
}

impl __unordered_map_hasher_NativeModule_ptr_bccf {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut NativeModule) -> usize {
        (*(&raw mut self as *const hash_NativeModule_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_NativeModule_ptr_a311 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut NativeModule) -> usize {
        (*(&raw mut self as *const hash_NativeModule_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_NativeModule_ptr_59dc {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut NativeModule) -> usize {
        (*(&raw mut self as *const hash_NativeModule_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_NativeModule_ptr_26f3 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut NativeModule) -> usize {
        (*(&raw mut self as *const hash_NativeModule_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_706e {
    #[inline]
    pub unsafe fn call(mut self, __x: *const StackEntryWrapperCacheKey) -> usize {
        (*(&raw mut self as *const StackEntryWrapperCacheKey_Hash)).call(__x)
    }
}

impl __unordered_map_hasher_String16_06fd {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_942c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_96fc {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_e2f0 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_f84a {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_cf84 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_String16_31cf {
    #[inline]
    pub unsafe fn call(mut self, __x: *const String16) -> usize { (*(&raw mut self as *const hash_String16)).call(__x) }
}

impl __unordered_map_hasher_a418 {
    #[inline]
    pub unsafe fn call(mut self, __x: V8Debugger_CachedStackFrameKey) -> usize {
        (*(&raw mut self as *const V8Debugger_CachedStackFrameKey_Hash)).call(__x)
    }
}

impl __unordered_map_hasher_1863 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut V8DebuggerAgentImpl) -> usize {
        (*(&raw mut self as *const hash_V8DebuggerAgentImpl_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_e54a {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut V8RuntimeAgentImpl) -> usize {
        (*(&raw mut self as *const hash_V8RuntimeAgentImpl_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_void_ptr_3189 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut rt::c_void) -> usize { (*(&raw mut self as *const hash_void_ptr)).call(__x) }
}

impl __unordered_map_hasher_void_ptr_f2fa {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut rt::c_void) -> usize { (*(&raw mut self as *const hash_void_ptr)).call(__x) }
}

impl __unordered_map_hasher_void_ptr_b843 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut rt::c_void) -> usize { (*(&raw mut self as *const hash_void_ptr)).call(__x) }
}

impl __unordered_map_hasher_NativeModule_ptr_26f3 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_hash_NativeModule_ptr(this as *mut hash_NativeModule_ptr, __y as *mut hash_NativeModule_ptr);
    }
}

#[inline]
pub unsafe fn swap_NativeModule_ptr_cb1e(
    __x: *mut __unordered_map_hasher_NativeModule_ptr_26f3,
    __y: *mut __unordered_map_hasher_NativeModule_ptr_26f3,
) {
    __unordered_map_hasher_NativeModule_ptr_26f3::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_Block_ptr_d77e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_Block_ptr_0ea2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_LoadOp_ptr_0977 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_986b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_ac7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_e538 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_2897 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_c0c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_c6e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_f08e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_6aaf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_aa65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_3423 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_c30d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_void_ptr_4e1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_void_ptr_6f25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_void_ptr_1237 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_39bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_7bb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_1584 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_2f79 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_c8e5 {
    pub _empty: u8,
}

impl __unordered_map_equal_i32_c8e5 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_i32::__Cr_op_assign_equal_to_i32_ref_27af1(
            this as *mut equal_to_i32,
            *(&raw mut p1 as *mut equal_to_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_40ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_fb7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_a4c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_72e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_ee41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_188f {
    pub _empty: u8,
}

impl __unordered_map_equal_i32_188f {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_i32::__Cr_op_assign_equal_to_i32_ref_27af1(
            this as *mut equal_to_i32,
            *(&raw mut p1 as *mut equal_to_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_f3e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_6a66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_0c2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_a888 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_b20f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_4ffd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_592d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_7335 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_2481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_3e1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_c415 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_24c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_5f5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_195e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_fd9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_e64a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_5552 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_i32_f158 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_isize_eb22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_pair_i32_i8_6c51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_pair_i32_i32_ae1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_pair_isize_i8_b10c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_ed99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_c527 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_1c98 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_b450 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_00f9 {
    pub _empty: u8,
}

impl __unordered_map_equal_00f9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_tuple_ValueNode_ptr_i32::op_assign(
            this as *mut equal_to_tuple_ValueNode_ptr_i32,
            *(&raw mut p1 as *mut equal_to_tuple_ValueNode_ptr_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_e979 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_011a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_d18a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_10e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_3617 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_5d0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_1243 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_eb88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_e9e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_67ca {
    pub _empty: u8,
}

impl __unordered_map_equal_u32_67ca {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_u32::op_assign(this as *mut equal_to_u32, *(&raw mut p1 as *mut equal_to_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_ccec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_5baf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_219e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_d87c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_47fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_867d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_4614 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_8da8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_906d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_2e8b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_e620 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_JSDispatchHandle_bc35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_ThreadId_f6be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_BasePage_ptr_03fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Builtin_8819 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Builtin_237f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Builtin_cedc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Builtin_26b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Builtin_43b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_c0fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_ce95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Handle_Module_edde {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Handle_String__ee97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_InstanceType_5065 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Isolate_ptr_06e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Isolate_ptr_95fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Isolate_ptr_ec5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Isolate_ptr_a6b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_MemoryChunk_ptr_5142 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_MutablePage_ptr_e5cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_MutablePage_ptr_2bad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Sample_ptr_597b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Scope_ptr_3bbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_FunctionSig_5abb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_8086 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_c2fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_9fec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_a99a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_6fa2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Tagged_Map_a5b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_FeedbackSource_654c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_FrameStateInput_1220 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Node_ptr_3fcf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Node_ptr_9cc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Node_ptr_5bfc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_5c4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_RpoNumber_cf4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_OpIndex_dde8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_OpIndex_4d82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_OpIndex_6705 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_OpIndex_b622 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_OpIndex_bedd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_53b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_1372 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_ValueNode_ptr_b64c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Bytecode_8636 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_f57b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_24bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_NativeModule_ptr_59c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_NativeModule_ptr_ca4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_NativeModule_ptr_46c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_NativeModule_ptr_8cfd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_2779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_6a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_1dda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_5698 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_14c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_9ec0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_7d4d {
    pub _empty: u8,
}

impl __unordered_map_equal_String16_7d4d {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_String16::op_assign(this as *mut equal_to_String16, *(&raw mut p1 as *mut equal_to_String16));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_String16_bdd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_e3c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_35e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_9cda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_void_ptr_04d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_void_ptr_820f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_void_ptr_0e93 {
    pub _empty: u8,
}

impl __unordered_map_equal_ac7a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_e538 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_2897 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_c6e1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_f08e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_aa65 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_3423 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_c30d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_void_ptr_4e1e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_void_ptr_6f25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_void_ptr_1237 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_39bf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_7bb9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_1584 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_2f79 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_c8e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_40ad {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_fb7d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_a4c3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_72e0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_ee41 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_188f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_f3e0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_6a66 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_0c2c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_a888 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_b20f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_592d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_7335 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_2481 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_3e1d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_c415 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_5552 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_f158 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_pair_i32_i32_ae1e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_ed99 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_c527 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_1c98 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_b450 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_011a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_d18a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_10e4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_3617 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_67ca {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_ccec {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_5baf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_219e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_d87c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_47fb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_867d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_4614 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_8da8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_906d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_2e8b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_e620 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_JSDispatchHandle_bc35 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_ThreadId_f6be {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_BasePage_ptr_03fe {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Builtin_8819 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Builtin_237f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Builtin_cedc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Builtin_26b1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Builtin_43b4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_c0fd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_ce95 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_InstanceType_5065 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Isolate_ptr_06e4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Isolate_ptr_95fe {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Isolate_ptr_ec5a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Isolate_ptr_a6b4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_MemoryChunk_ptr_5142 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_MutablePage_ptr_e5cd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_MutablePage_ptr_2bad {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Sample_ptr_597b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Scope_ptr_3bbd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_8086 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_c2fd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_9fec {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_a99a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_6fa2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Tagged_Map_a5b8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_ValueNode_ptr_b64c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Bytecode_8636 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_f57b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_24bb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_NativeModule_ptr_59c6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_NativeModule_ptr_ca4b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_NativeModule_ptr_46c4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_NativeModule_ptr_8cfd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_2779 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_6a25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_1dda {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_5698 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_14c3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_9ec0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_7d4d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_String16_bdd2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_e3c6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_35e1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_9cda {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_void_ptr_04d1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_void_ptr_820f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_void_ptr_0e93 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_Block_ptr_d77e {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_Block_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_Block_ptr_0ea2 {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_Block_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_LoadOp_ptr_0977 {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_LoadOp_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_986b {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_Simd128ReplaceLaneOp_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_c0c0 {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_BasicBlock_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_6aaf {
    #[inline]
    pub unsafe fn new(__p: equal_to_const_NodeBase_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_4ffd {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_24c4 {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_5f5c {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_195e {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_fd9f {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_i32_e64a {
    #[inline]
    pub unsafe fn new(__p: equal_to_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_isize_eb22 {
    #[inline]
    pub unsafe fn new(__p: equal_to_isize) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_pair_i32_i8_6c51 {
    #[inline]
    pub unsafe fn new(__p: equal_to_pair_i32_i8) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_pair_isize_i8_b10c {
    #[inline]
    pub unsafe fn new(__p: equal_to_pair_isize_i8) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_00f9 {
    #[inline]
    pub unsafe fn new(__p: equal_to_tuple_ValueNode_ptr_i32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_e979 {
    #[inline]
    pub unsafe fn new(__p: equal_to_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_5d0e {
    #[inline]
    pub unsafe fn new(__p: equal_to_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_1243 {
    #[inline]
    pub unsafe fn new(__p: equal_to_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_eb88 {
    #[inline]
    pub unsafe fn new(__p: equal_to_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_e9e7 {
    #[inline]
    pub unsafe fn new(__p: equal_to_u32) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Handle_Module_edde {
    #[inline]
    pub unsafe fn new(__p: ModuleHandleEqual) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Handle_String__ee97 {
    #[inline]
    pub unsafe fn new(__p: StringHandleEqual) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_FunctionSig_5abb {
    #[inline]
    pub unsafe fn new(__p: equal_to_FunctionSig) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_FeedbackSource_654c {
    #[inline]
    pub unsafe fn new(__p: FeedbackSource_Equal) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_FrameStateInput_1220 {
    #[inline]
    pub unsafe fn new(__p: InstructionSelector_FrameStateInput_Equal) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Node_ptr_3fcf {
    #[inline]
    pub unsafe fn new(__p: equal_to_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Node_ptr_9cc4 {
    #[inline]
    pub unsafe fn new(__p: equal_to_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Node_ptr_5bfc {
    #[inline]
    pub unsafe fn new(__p: equal_to_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_5c4d {
    #[inline]
    pub unsafe fn new(__p: PropertyAccessTarget_Equal) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_RpoNumber_cf4e {
    #[inline]
    pub unsafe fn new(__p: equal_to_RpoNumber) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_OpIndex_dde8 {
    #[inline]
    pub unsafe fn new(__p: equal_to_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_OpIndex_4d82 {
    #[inline]
    pub unsafe fn new(__p: equal_to_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_OpIndex_6705 {
    #[inline]
    pub unsafe fn new(__p: equal_to_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_OpIndex_b622 {
    #[inline]
    pub unsafe fn new(__p: equal_to_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_OpIndex_bedd {
    #[inline]
    pub unsafe fn new(__p: equal_to_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_53b6 {
    #[inline]
    pub unsafe fn new(__p: equal_to_WasmMemoryAddress) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_1372 {
    #[inline]
    pub unsafe fn new(__p: equal_to_InlinedAllocation_ptr) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_3423 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_c9b4, __y: pair_c9b4) -> bool {
        (*(&raw mut self as *const equal_to_const_WasmCode_ptr)).call(__x.first, __y.first)
    }
}

impl __unordered_map_equal_u32_011a {
    #[inline]
    pub unsafe fn call_pair_const_u32_vector_u32_ref(
        mut self,
        __x: *const pair_const_u32_vector_u32,
        __y: *const pair_const_u32_vector_u32,
    ) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, (*__y).first)
    }
}

impl __unordered_map_equal_u32_10e4 {
    #[inline]
    pub unsafe fn call_pair_const_u32_usize_ptr_ref(
        mut self,
        __x: pair_const_u32_usize_ptr,
        __y: pair_const_u32_usize_ptr,
    ) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y.first)
    }
}

impl __unordered_map_equal_Isolate_ptr_95fe {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_58c7, __y: pair_58c7) -> bool {
        (*(&raw mut self as *const equal_to_Isolate_ptr)).call(__x.first, __y.first)
    }
}

impl __unordered_map_equal_6fa2 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_1c35, __y: *const pair_1c35) -> bool {
        (*(&raw mut self as *const equal_to_Tagged_HeapObject)).call((*__x).first, (*__y).first)
    }
}

impl __unordered_map_equal_OpIndex_6705 {
    #[inline]
    pub unsafe fn call_pair_const_OpIndex_PackNode_ptr_ref(
        mut self,
        __x: pair_const_OpIndex_PackNode_ptr,
        __y: pair_const_OpIndex_PackNode_ptr,
    ) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call(__x.first, __y.first)
    }
}

impl __unordered_map_equal_const_Block_ptr_d77e {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Block_ptr_IterationCount, __y: *const Block) -> bool {
        (*(&raw mut self as *const equal_to_const_Block_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_const_Block_ptr_0ea2 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Block_ptr_LoopInfo, __y: *const Block) -> bool {
        (*(&raw mut self as *const equal_to_const_Block_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_const_LoadOp_ptr_0977 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_LoadOp_ptr_b329, __y: *const LoadOp) -> bool {
        (*(&raw mut self as *const equal_to_const_LoadOp_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_986b {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_7640, __y: *const Simd128ReplaceLaneOp) -> bool {
        (*(&raw mut self as *const equal_to_const_Simd128ReplaceLaneOp_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_ac7a {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_3fd4, __y: *const BasicBlock) -> bool {
        (*(&raw mut self as *const equal_to_const_BasicBlock_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_e538 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_f3ab, __y: *const BasicBlock) -> bool {
        (*(&raw mut self as *const equal_to_const_BasicBlock_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_2897 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_399f, __y: *const BasicBlock) -> bool {
        (*(&raw mut self as *const equal_to_const_BasicBlock_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_c0c0 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_BasicBlock_ptr_Block_ptr, __y: *const BasicBlock) -> bool {
        (*(&raw mut self as *const equal_to_const_BasicBlock_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_c6e1 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_DeoptFrame_ptr_i32, __y: *const DeoptFrame) -> bool {
        (*(&raw mut self as *const equal_to_const_DeoptFrame_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_f08e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_6cf0, __y: *const NodeBase) -> bool {
        (*(&raw mut self as *const equal_to_const_NodeBase_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_6aaf {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_NodeBase_ptr_OpIndex, __y: *const NodeBase) -> bool {
        (*(&raw mut self as *const equal_to_const_NodeBase_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_aa65 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_VirtualObject_ptr_i32, __y: *const VirtualObject) -> bool {
        (*(&raw mut self as *const equal_to_const_VirtualObject_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_3423 {
    #[inline]
    pub unsafe fn call_WasmCode_ptr_ref(mut self, __x: pair_c9b4, __y: *const WasmCode) -> bool {
        (*(&raw mut self as *const equal_to_const_WasmCode_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_c30d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_3afd, __y: *const WasmCode) -> bool {
        (*(&raw mut self as *const equal_to_const_WasmCode_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_const_void_ptr_4e1e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_void_ptr_void_ptr_ptr, __y: *const rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_const_void_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_const_void_ptr_6f25 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_void_ptr_c98d, __y: *const rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_const_void_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_const_void_ptr_1237 {
    #[inline]
    pub unsafe fn call(mut self, __x: __Cr_pair_const_void_ptr_usize_ee42e, __y: *const rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_const_void_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_39bf {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_a004, __y: *mut PageMemoryRegion) -> bool {
        (*(&raw mut self as *const equal_to_PageMemoryRegion_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_7bb9 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_i32, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_1584 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_de31, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_2f79 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_set_Builtin, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_c8e5 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_f71e, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_40ad {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_3936, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_fb7d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_6dc7, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_a4c3 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_8970, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_72e0 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_ee60, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_ee41 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_vector_i32, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_188f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_ProfileStackTrace, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_f3e0 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_vector_Sampler_ptr, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_6a66 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_3b35, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_0c2c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_534b, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_a888 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_usize, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_b20f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_Global_Value, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_4ffd {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_71f1, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_592d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_SmallVector_i32_32, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_7335 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_ScriptData, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_2481 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_Handle_Object, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_3e1d {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_Handle_ScopeInfo, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_c415 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_Tagged_ScopeInfo, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_24c4 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_Constant, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_5f5c {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_ScheduleGraphNode_ptr, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_195e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_Node_ptr, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_fd9f {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_5d17, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_e64a {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_Variable, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_i32_5552 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_String16, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_i32_f158 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_i32_V8DebuggerId, __y: i32) -> bool {
        (*(&raw mut self as *const equal_to_i32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_isize_eb22 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_isize_Node_ptr, __y: isize) -> bool {
        (*(&raw mut self as *const equal_to_isize)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_i32_i8_6c51 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_pair_i32_i8_Node_ptr, __y: pair_i32_i8) -> bool {
        (*(&raw mut self as *const equal_to_pair_i32_i8)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_i32_i32_ae1e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_pair_i32_i32_i32, __y: pair_i32_i32) -> bool {
        (*(&raw mut self as *const equal_to_pair_i32_i32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_pair_isize_i8_b10c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_pair_isize_i8_Node_ptr, __y: pair_isize_i8) -> bool {
        (*(&raw mut self as *const equal_to_pair_isize_i8)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_string_ed99 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_i32, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_c527 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_vector_Flag_ptr, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_1c98 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_Builtin, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_b450 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_InstanceType, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_00f9 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_f7aa, __y: *const tuple_ValueNode_ptr_i32) -> bool {
        (*(&raw mut self as *const equal_to_tuple_ValueNode_ptr_i32)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_u32_011a {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_u32_vector_u32, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_u32_d18a {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_u32, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_10e4 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_usize_ptr, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_3617 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_BranchHint, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_5d0e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_47c0, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_1243 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_acfb, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_eb88 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_u32_State, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_u32_e9e7 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_VirtualObject_ptr, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_67ca {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_u32_BranchHintMap, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_u32_ccec {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_u32_FunctionTypeFeedback, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_5baf {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_const_u8_ptr, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_219e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_const_u16_ptr, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_d87c {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_unique_ptr_i8_array, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_47fb {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_vector_usize, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365((*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_867d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_418c, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365((*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_4614 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_u32, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_8da8 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_u32, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_906d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_Global_Context, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365((*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_2e8b {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_Cancelable_ptr, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_usize_e620 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_void_ptr, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_JSDispatchHandle_bc35 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_JSDispatchHandle_u32, __y: JSDispatchHandle) -> bool {
        (*(&raw mut self as *const equal_to_JSDispatchHandle)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_ThreadId_f6be {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_ThreadId_3104, __y: ThreadId) -> bool {
        (*(&raw mut self as *const equal_to_ThreadId)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_BasePage_ptr_03fe {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_6c8f, __y: *mut BasePage) -> bool {
        (*(&raw mut self as *const equal_to_BasePage_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Builtin_8819 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Builtin_c3f5, __y: Builtin) -> bool {
        (*(&raw mut self as *const equal_to_Builtin)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_Builtin_237f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Builtin_CallProbabilities, __y: Builtin) -> bool {
        (*(&raw mut self as *const equal_to_Builtin)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_Builtin_cedc {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Builtin_u32, __y: Builtin) -> bool {
        (*(&raw mut self as *const equal_to_Builtin)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Builtin_26b1 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Builtin_CallProbability, __y: Builtin) -> bool {
        (*(&raw mut self as *const equal_to_Builtin)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Builtin_43b4 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Builtin_Cluster_ptr, __y: Builtin) -> bool {
        (*(&raw mut self as *const equal_to_Builtin)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_c0fd {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_f37d, __y: CodeEntryAndPosition) -> bool {
        (*(&raw mut self as *const ProfileNode_Equals)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_ce95 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Handle_HeapObject_usize, __y: Handle_HeapObject) -> bool {
        (*(&raw mut self as *const Handle_HeapObject_equal_to)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Handle_Module_edde {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_0776, __y: Handle_Module) -> bool {
        (*(&raw mut self as *const ModuleHandleEqual))
            .call(DirectHandle_Module::new_Module(__x.first), DirectHandle_Module::new_Module(__y))
    }
}

impl __unordered_map_equal_Handle_String__ee97 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_1640, __y: Handle_String_) -> bool {
        (*(&raw mut self as *const StringHandleEqual))
            .call(DirectHandle_String_::new_String_(__x.first), DirectHandle_String_::new_String_(__y))
    }
}

impl __unordered_map_equal_InstanceType_5065 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_b3e6, __y: InstanceType) -> bool {
        (*(&raw mut self as *const equal_to_InstanceType)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_Isolate_ptr_06e4 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_c629, __y: *mut Isolate) -> bool {
        (*(&raw mut self as *const equal_to_Isolate_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Isolate_ptr_95fe {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref(mut self, __x: pair_58c7, __y: *mut Isolate) -> bool {
        (*(&raw mut self as *const equal_to_Isolate_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Isolate_ptr_ec5a {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_8a5b, __y: *mut Isolate) -> bool {
        (*(&raw mut self as *const equal_to_Isolate_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Isolate_ptr_a6b4 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_24f3, __y: *mut Isolate) -> bool {
        (*(&raw mut self as *const equal_to_Isolate_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_MemoryChunk_ptr_5142 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_3980, __y: *mut MemoryChunk) -> bool {
        (*(&raw mut self as *const equal_to_MemoryChunk_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_MutablePage_ptr_e5cd {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_MutablePage_ptr_isize, __y: *mut MutablePage) -> bool {
        (*(&raw mut self as *const equal_to_MutablePage_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_MutablePage_ptr_2bad {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_71a7, __y: *mut MutablePage) -> bool {
        (*(&raw mut self as *const equal_to_MutablePage_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Sample_ptr_597b {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Sample_ptr_aadb, __y: *mut SamplingHeapProfiler_Sample) -> bool {
        (*(&raw mut self as *const equal_to_Sample_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Scope_ptr_3bbd {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Scope_ptr_i32, __y: *mut Scope) -> bool {
        (*(&raw mut self as *const equal_to_Scope_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_FunctionSig_5abb {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_82de, __y: *const FunctionSig) -> bool {
        (*(&raw mut self as *const equal_to_FunctionSig)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_8086 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_0cf4, __y: Tagged_EphemeronHashTable) -> bool {
        (*(&raw mut self as *const equal_to_Tagged_EphemeronHashTable)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_c2fd {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_e8fa, __y: Tagged_HeapObject) -> bool {
        (*(&raw mut self as *const Object_KeyEqualSafe)).call(
            Tagged_Object::new_TaggedImpl_1_usize(__x.first.base),
            Tagged_Object::new_TaggedImpl_1_usize(__y.base),
        )
    }
}

impl __unordered_map_equal_9fec {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_c714, __y: Tagged_HeapObject) -> bool {
        (*(&raw mut self as *const Object_KeyEqualSafe)).call(
            Tagged_Object::new_TaggedImpl_1_usize(__x.first.base),
            Tagged_Object::new_TaggedImpl_1_usize(__y.base),
        )
    }
}

impl __unordered_map_equal_a99a {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_b12d, __y: Tagged_HeapObject) -> bool {
        (*(&raw mut self as *const equal_to_Tagged_HeapObject)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_6fa2 {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ref(mut self, __x: *const pair_1c35, __y: Tagged_HeapObject) -> bool {
        (*(&raw mut self as *const equal_to_Tagged_HeapObject)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_Tagged_Map_a5b8 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Tagged_Map_7408, __y: Tagged_Map) -> bool {
        (*(&raw mut self as *const equal_to_Tagged_Map)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_FeedbackSource_654c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_cfb2, __y: FeedbackSource) -> bool {
        (*(&raw mut self as *const FeedbackSource_Equal)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_Node_ptr_3fcf {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Node_ptr_bool, __y: *mut Node) -> bool {
        (*(&raw mut self as *const equal_to_Node_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Node_ptr_9cc4 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Node_ptr_i32, __y: *mut Node) -> bool {
        (*(&raw mut self as *const equal_to_Node_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Node_ptr_5bfc {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Node_ptr_e8ba, __y: *mut Node) -> bool {
        (*(&raw mut self as *const equal_to_Node_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_5c4d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_454e, __y: *const PropertyAccessTarget) -> bool {
        (*(&raw mut self as *const PropertyAccessTarget_Equal)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_RpoNumber_cf4e {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_RpoNumber_2ac4, __y: RpoNumber) -> bool {
        (*(&raw mut self as *const equal_to_RpoNumber)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_OpIndex_dde8 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_OpIndex_99ac, __y: OpIndex) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_OpIndex_4d82 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_OpIndex_dd4e, __y: OpIndex) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_OpIndex_6705 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_OpIndex_PackNode_ptr, __y: OpIndex) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_OpIndex_b622 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const __Cr_pair_const_OpIndex_BaseData_6c8c3, __y: OpIndex) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_OpIndex_bedd {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_OpIndex_ValueType, __y: OpIndex) -> bool {
        (*(&raw mut self as *const equal_to_OpIndex)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_53b6 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_df50, __y: WasmMemoryAddress) -> bool {
        (*(&raw mut self as *const equal_to_WasmMemoryAddress)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_1372 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_70af, __y: *mut InlinedAllocation) -> bool {
        (*(&raw mut self as *const equal_to_InlinedAllocation_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_ValueNode_ptr_b64c {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_5713, __y: *mut ValueNode) -> bool {
        (*(&raw mut self as *const equal_to_ValueNode_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_Bytecode_8636 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Bytecode_0f59, __y: Bytecode) -> bool {
        (*(&raw mut self as *const equal_to_Bytecode)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_f57b {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_01e1, __y: *mut AsyncCompileJob) -> bool {
        (*(&raw mut self as *const equal_to_AsyncCompileJob_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_24bb {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_9265, __y: *const ImportWrapperCacheKey) -> bool {
        (*(&raw mut self as *const equal_to_ImportWrapperCacheKey)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_59c6 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_7c56, __y: *mut NativeModule) -> bool {
        (*(&raw mut self as *const equal_to_NativeModule_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_ca4b {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_c823, __y: *mut NativeModule) -> bool {
        (*(&raw mut self as *const equal_to_NativeModule_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_46c4 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_4b1c, __y: *mut NativeModule) -> bool {
        (*(&raw mut self as *const equal_to_NativeModule_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_8cfd {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_8f31, __y: *mut NativeModule) -> bool {
        (*(&raw mut self as *const equal_to_NativeModule_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_2779 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_90cb, __y: StackEntryWrapperCacheKey) -> bool {
        (*(&raw mut self as *const equal_to_StackEntryWrapperCacheKey)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_6a25 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_041c, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_1dda {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_50e4, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_5698 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_unique_ptr_Value, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_14c3 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_unordered_set_i32, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_9ec0 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_vector_i32, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_7d4d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_011b, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_String16_bdd2 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_String16_7018, __y: *const String16) -> bool {
        (*(&raw mut self as *const equal_to_String16)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_e3c6 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_d8d8, __y: V8Debugger_CachedStackFrameKey) -> bool {
        (*(&raw mut self as *const V8Debugger_CachedStackFrameKey_Equal)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_35e1 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_a4c2, __y: *mut V8DebuggerAgentImpl) -> bool {
        (*(&raw mut self as *const equal_to_V8DebuggerAgentImpl_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_9cda {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_V8RuntimeAgentImpl_ptr_i32, __y: *mut V8RuntimeAgentImpl) -> bool {
        (*(&raw mut self as *const equal_to_V8RuntimeAgentImpl_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_void_ptr_04d1 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_void_ptr_43a2, __y: *mut rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_void_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_void_ptr_820f {
    #[inline]
    pub unsafe fn call(mut self, __x: __Cr_pair_const_void_ptr_usize_3db30, __y: *mut rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_void_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_void_ptr_0e93 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_void_ptr_6be0, __y: *mut rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_void_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_NativeModule_ptr_8cfd {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_equal_to_NativeModule_ptr(this as *mut equal_to_NativeModule_ptr, __y as *mut equal_to_NativeModule_ptr);
    }
}

#[inline]
pub unsafe fn swap_NativeModule_ptr_70c8(
    __x: *mut __unordered_map_equal_NativeModule_ptr_8cfd,
    __y: *mut __unordered_map_equal_NativeModule_ptr_8cfd,
) {
    __unordered_map_equal_NativeModule_ptr_8cfd::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_bab6 {
    pub __i_: __hash_iterator_cdaf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3f93 {
    pub __i_: __hash_iterator_baf0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3ef5 {
    pub __i_: __hash_iterator_6ffe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4f70 {
    pub __i_: __hash_iterator_4b7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_40ce {
    pub __i_: __hash_iterator_92bd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fa90 {
    pub __i_: __hash_iterator_29c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b521 {
    pub __i_: __hash_iterator_d12a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_a4a9 {
    pub __i_: __hash_iterator_22bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_18a3 {
    pub __i_: __hash_iterator_8167,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e681 {
    pub __i_: __hash_iterator_cb27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_f650 {
    pub __i_: __hash_iterator_d34d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c68b {
    pub __i_: __hash_iterator_1be2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_19fa {
    pub __i_: __hash_iterator_a716,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c8ec {
    pub __i_: __hash_iterator_0910,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_787a {
    pub __i_: __hash_iterator_083d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9445 {
    pub __i_: __hash_iterator_5e59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2c2b {
    pub __i_: __hash_iterator_598b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_045e {
    pub __i_: __hash_iterator_24f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_cde8 {
    pub __i_: __hash_iterator_28a9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_41e0 {
    pub __i_: __hash_iterator_7f98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3ee7 {
    pub __i_: __hash_iterator_4d51,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e6ec {
    pub __i_: __hash_iterator_db80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_652a {
    pub __i_: __hash_iterator_9a5f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_bc4e {
    pub __i_: __hash_iterator_d11f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_1cae {
    pub __i_: __hash_iterator_18b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3260 {
    pub __i_: __hash_iterator_2039,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b99c {
    pub __i_: __hash_iterator_0e43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0ce7 {
    pub __i_: __hash_iterator_2618,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_bed7 {
    pub __i_: __hash_iterator_9176,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_65f4 {
    pub __i_: __hash_iterator_b9d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e9d4 {
    pub __i_: __hash_iterator_322c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_f1dd {
    pub __i_: __hash_iterator_f489,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_78b7 {
    pub __i_: __hash_iterator_9b64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_ba50 {
    pub __i_: __hash_iterator_4955,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3599 {
    pub __i_: __hash_iterator_75f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fbad {
    pub __i_: __hash_iterator_b20e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0792 {
    pub __i_: __hash_iterator_5304,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_60f5 {
    pub __i_: __hash_iterator_7d72,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2069 {
    pub __i_: __hash_iterator_535a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_da83 {
    pub __i_: __hash_iterator_6a5e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_a046 {
    pub __i_: __hash_iterator_ece2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3996 {
    pub __i_: __hash_iterator_e31d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_8e44 {
    pub __i_: __hash_iterator_2898,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_bea4 {
    pub __i_: __hash_iterator_3431,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e611 {
    pub __i_: __hash_iterator_1686,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2f15 {
    pub __i_: __hash_iterator_d41a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_f8fe {
    pub __i_: __hash_iterator_328f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d003 {
    pub __i_: __hash_iterator_7e3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0986 {
    pub __i_: __hash_iterator_5ebb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_95a2 {
    pub __i_: __hash_iterator_beac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3137 {
    pub __i_: __hash_iterator_0794,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b16b {
    pub __i_: __hash_iterator_f862,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_02f6 {
    pub __i_: __hash_iterator_4965,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_36d3 {
    pub __i_: __hash_iterator_88c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_01be {
    pub __i_: __hash_iterator_5bba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3019 {
    pub __i_: __hash_iterator_b0c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4fd2 {
    pub __i_: __hash_iterator_8551,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9441 {
    pub __i_: __hash_iterator_5e23,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_59a8 {
    pub __i_: __hash_iterator_af9e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_85c1 {
    pub __i_: __hash_iterator_6a6c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_6a78 {
    pub __i_: __hash_iterator_10a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b199 {
    pub __i_: __hash_iterator_00db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4519 {
    pub __i_: __hash_iterator_46a2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9483 {
    pub __i_: __hash_iterator_966a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_91d1 {
    pub __i_: __hash_iterator_b055,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d621 {
    pub __i_: __hash_iterator_ac7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d206 {
    pub __i_: __hash_iterator_629a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_92f7 {
    pub __i_: __hash_iterator_ffdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_40d1 {
    pub __i_: __hash_iterator_0646,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4ede {
    pub __i_: __hash_iterator_5b61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_7f9e {
    pub __i_: __hash_iterator_7341,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_49b6 {
    pub __i_: __hash_iterator_5206,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_56fe {
    pub __i_: __hash_iterator_af18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0d09 {
    pub __i_: __hash_iterator_0ce8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_5506 {
    pub __i_: __hash_iterator_49d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_a8ad {
    pub __i_: __hash_iterator_5207,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_be2e {
    pub __i_: __hash_iterator_7b5b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_832a {
    pub __i_: __hash_iterator_cd8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4139 {
    pub __i_: __hash_iterator_e3ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b739 {
    pub __i_: __hash_iterator_c3e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3f67 {
    pub __i_: __hash_iterator_985d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d6da {
    pub __i_: __hash_iterator_1d7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9e4c {
    pub __i_: __hash_iterator_bdd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e778 {
    pub __i_: __hash_iterator_67bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0150 {
    pub __i_: __hash_iterator_29f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_59c7 {
    pub __i_: __hash_iterator_0092,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_dfef {
    pub __i_: __hash_iterator_5234,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_497e {
    pub __i_: __hash_iterator_7868,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b3cb {
    pub __i_: __hash_iterator_621f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3c02 {
    pub __i_: __hash_iterator_7535,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2b09 {
    pub __i_: __hash_iterator_7d6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_cdd0 {
    pub __i_: __hash_iterator_7869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_403a {
    pub __i_: __hash_iterator_b36f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_f710 {
    pub __i_: __hash_iterator_9128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_29ba {
    pub __i_: __hash_iterator_d6f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_05b6 {
    pub __i_: __hash_iterator_0ae0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_6e72 {
    pub __i_: __hash_iterator_dec6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d7dc {
    pub __i_: __hash_iterator_29a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2f5d {
    pub __i_: __hash_iterator_65d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c1a6 {
    pub __i_: __hash_iterator_60ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b12c {
    pub __i_: __hash_iterator_2436,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_3a7d {
    pub __i_: __hash_iterator_846e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_f53e {
    pub __i_: __hash_iterator_ba9d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_52a1 {
    pub __i_: __hash_iterator_7d0b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_213d {
    pub __i_: __hash_iterator_64cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9ceb {
    pub __i_: __hash_iterator_68a5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_78e1 {
    pub __i_: __hash_iterator_d0d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9cec {
    pub __i_: __hash_iterator_d2b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fcba {
    pub __i_: __hash_iterator_4b33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c569 {
    pub __i_: __hash_iterator_273b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_0d47 {
    pub __i_: __hash_iterator_004f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_356f {
    pub __i_: __hash_iterator_ae29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_61cd {
    pub __i_: __hash_iterator_c3f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e278 {
    pub __i_: __hash_iterator_278c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_ec4b {
    pub __i_: __hash_iterator_2d35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b1e8 {
    pub __i_: __hash_iterator_d951,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_1028 {
    pub __i_: __hash_iterator_b7d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_5637 {
    pub __i_: __hash_iterator_36ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_9450 {
    pub __i_: __hash_iterator_3c75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_8b84 {
    pub __i_: __hash_iterator_5359,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e671 {
    pub __i_: __hash_iterator_f6bd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c825 {
    pub __i_: __hash_iterator_feec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_864f {
    pub __i_: __hash_iterator_b114,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_544d {
    pub __i_: __hash_iterator_0399,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fc4e {
    pub __i_: __hash_iterator_57ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_cabf {
    pub __i_: __hash_iterator_47a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_2f3f {
    pub __i_: __hash_iterator_9f2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_94a7 {
    pub __i_: __hash_iterator_a10e,
}

impl __hash_map_iterator_e778 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_iterator_67bc::new() } }
}

impl __hash_map_iterator_bab6 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_cdaf) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3f93 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_baf0) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3ef5 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_6ffe) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4f70 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_4b7d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_40ce {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_92bd) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fa90 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_29c7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b521 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d12a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_a4a9 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_22bc) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_18a3 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_8167) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e681 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_cb27) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_f650 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d34d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c68b {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_1be2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_19fa {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_a716) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c8ec {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0910) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_787a {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_083d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9445 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5e59) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2c2b {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_598b) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_045e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_24f7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_cde8 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_28a9) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_41e0 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7f98) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3ee7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_4d51) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e6ec {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_db80) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_652a {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9a5f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_bc4e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d11f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_1cae {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_18b6) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3260 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_2039) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b99c {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0e43) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0ce7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_2618) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_bed7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9176) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_65f4 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b9d3) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e9d4 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_322c) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_f1dd {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_f489) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_78b7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9b64) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_ba50 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_4955) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3599 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_75f2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fbad {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b20e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0792 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5304) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_60f5 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7d72) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2069 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_535a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_da83 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_6a5e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_a046 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_ece2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3996 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_e31d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_8e44 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_2898) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_bea4 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_3431) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e611 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_1686) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2f15 {
    #[inline]
    pub unsafe fn new___hash_iterator_d41a(__i: __hash_iterator_d41a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_f8fe {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_328f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d003 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7e3c) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0986 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5ebb) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_95a2 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_beac) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3137 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0794) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b16b {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_f862) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_02f6 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_4965) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_36d3 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_88c8) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_01be {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5bba) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3019 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b0c5) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4fd2 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_8551) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9441 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5e23) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_59a8 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_af9e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_85c1 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_6a6c) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_6a78 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_10a3) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b199 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_00db) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4519 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_46a2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9483 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_966a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_91d1 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b055) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d621 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_ac7d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d206 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_629a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_92f7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_ffdf) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_40d1 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0646) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4ede {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5b61) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_7f9e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7341) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_49b6 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5206) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_56fe {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_af18) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0d09 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0ce8) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_5506 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_49d1) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_a8ad {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5207) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_be2e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7b5b) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_832a {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_cd8d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4139 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_e3ed) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b739 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_c3e7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3f67 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_985d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d6da {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_1d7e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9e4c {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_bdd4) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e778 {
    #[inline]
    pub unsafe fn new___hash_iterator_67bc(__i: __hash_iterator_67bc) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0150 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_29f6) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_59c7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0092) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_dfef {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5234) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_497e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7868) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b3cb {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_621f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3c02 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7535) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2b09 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7d6d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_cdd0 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7869) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_403a {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b36f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_f710 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9128) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_29ba {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d6f5) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_05b6 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0ae0) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_6e72 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_dec6) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d7dc {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_29a7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2f5d {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_65d5) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c1a6 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_60ae) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b12c {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_2436) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_3a7d {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_846e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_f53e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_ba9d) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_52a1 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7d0b) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_213d {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_64cc) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9ceb {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_68a5) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_78e1 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d0d2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9cec {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d2b8) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fcba {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_4b33) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c569 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_273b) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_0d47 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_004f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_356f {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_ae29) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_61cd {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_c3f5) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e278 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_278c) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_ec4b {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_2d35) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b1e8 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d951) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_1028 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b7d4) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_5637 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_36ff) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_9450 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_3c75) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_8b84 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_5359) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_e671 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_f6bd) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c825 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_feec) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_864f {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_b114) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_544d {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0399) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fc4e {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_57ce) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_cabf {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_47a0) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_2f3f {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9f2a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_94a7 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_a10e) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b521 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_DeoptFrame_ptr_i32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_e681 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_VirtualObject_ptr_i32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_c8ec {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_void_ptr_c98d { self.__i_.op_deref() }
}

impl __hash_map_iterator_787a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_void_ptr_usize_ee42e { self.__i_.op_deref() }
}

impl __hash_map_iterator_3ee7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_6dc7 { self.__i_.op_deref() }
}

impl __hash_map_iterator_bc4e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_vector_i32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_1cae {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_ProfileStackTrace { self.__i_.op_deref() }
}

impl __hash_map_iterator_60f5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_Node_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_a046 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_String16 { self.__i_.op_deref() }
}

impl __hash_map_iterator_8e44 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_isize_Node_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_bea4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_pair_i32_i8_Node_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_e611 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_pair_isize_i8_Node_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_95a2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_u32_u32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_36d3 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_u32_acfb { self.__i_.op_deref() }
}

impl __hash_map_iterator_40d1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_ThreadId_3104 { self.__i_.op_deref() }
}

impl __hash_map_iterator_4139 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_1640 { self.__i_.op_deref() }
}

impl __hash_map_iterator_3f67 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_c629 { self.__i_.op_deref() }
}

impl __hash_map_iterator_9e4c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_24f3 { self.__i_.op_deref() }
}

impl __hash_map_iterator_0150 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_MutablePage_ptr_isize { self.__i_.op_deref() }
}

impl __hash_map_iterator_59c7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_71a7 { self.__i_.op_deref() }
}

impl __hash_map_iterator_3c02 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_0cf4 { self.__i_.op_deref() }
}

impl __hash_map_iterator_3a7d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_OpIndex_99ac { self.__i_.op_deref() }
}

impl __hash_map_iterator_f53e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_OpIndex_dd4e { self.__i_.op_deref() }
}

impl __hash_map_iterator_52a1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_OpIndex_PackNode_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_213d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 { self.__i_.op_deref() }
}

impl __hash_map_iterator_c569 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_01e1 { self.__i_.op_deref() }
}

impl __hash_map_iterator_356f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_7c56 { self.__i_.op_deref() }
}

impl __hash_map_iterator_61cd {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_c823 { self.__i_.op_deref() }
}

impl __hash_map_iterator_e278 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_8f31 { self.__i_.op_deref() }
}

impl __hash_map_iterator_b1e8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_String16_041c { self.__i_.op_deref() }
}

impl __hash_map_iterator_e671 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_String16_011b { self.__i_.op_deref() }
}

impl __hash_map_iterator_544d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_a4c2 { self.__i_.op_deref() }
}

impl __hash_map_iterator_fc4e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_V8RuntimeAgentImpl_ptr_i32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_2f3f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_void_ptr_usize_3db30 { self.__i_.op_deref() }
}

impl __hash_map_iterator_3ef5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_LoadOp_ptr_b329 {
        pointer_traits_f713::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_4f70 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_7640 { pointer_traits_02be::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_40ce {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_f3ab { pointer_traits_513a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_fa90 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_BasicBlock_ptr_Block_ptr {
        pointer_traits_f85e::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_a4a9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_6cf0 { pointer_traits_8f97::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_18a3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_NodeBase_ptr_OpIndex {
        pointer_traits_00ca::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_e681 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_VirtualObject_ptr_i32 {
        pointer_traits_9604::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_f650 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_c9b4 { pointer_traits_62cd::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_c68b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_3afd { pointer_traits_cbdf::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_19fa {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_void_ptr_void_ptr_ptr {
        pointer_traits_d782::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_787a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_void_ptr_usize_ee42e {
        __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_2c2b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_de31 { pointer_traits_b455::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_045e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_set_Builtin {
        pointer_traits_pair_const_i32_set_Builtin_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_41e0 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_3936 { pointer_traits_f43b::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_3ee7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_6dc7 { pointer_traits_5c1a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_e6ec {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_8970 { pointer_traits_c4eb::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_652a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_ee60 { pointer_traits_9704::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_bc4e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_vector_i32 {
        pointer_traits_pair_const_i32_vector_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_1cae {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_ProfileStackTrace {
        pointer_traits_47f4::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3260 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_vector_Sampler_ptr {
        pointer_traits_00ae::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b99c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_3b35 { pointer_traits_b830::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_0ce7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_534b { pointer_traits_7a6f::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_bed7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_usize {
        pointer_traits_pair_const_i32_usize_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_65f4 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_71f1 { pointer_traits_c9c7::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_f1dd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_ScriptData {
        pointer_traits_pair_const_i32_ScriptData_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_78b7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_Handle_Object {
        pointer_traits_pair_const_i32_Handle_Object_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_ba50 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_Handle_ScopeInfo {
        pointer_traits_9621::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3599 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_Tagged_ScopeInfo {
        pointer_traits_3d4e::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_0792 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_ScheduleGraphNode_ptr {
        __Cr_pointer_traits_89f2_989f2::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_2069 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_5d17 { pointer_traits_e4ce::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_da83 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_Variable {
        pointer_traits_pair_const_i32_Variable_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_a046 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_String16 {
        pointer_traits_pair_const_i32_String16_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3996 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_V8DebuggerId {
        pointer_traits_pair_const_i32_V8DebuggerId_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_2f15 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_i32 {
        pointer_traits_pair_const_string_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_d003 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_f7aa { pointer_traits_a694::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_95a2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_u32 {
        pointer_traits_pair_const_u32_u32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3137 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_usize_ptr {
        pointer_traits_pair_const_u32_usize_ptr_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_02f6 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_47c0 { pointer_traits_dbc4::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_01be {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_State {
        pointer_traits_pair_const_u32_State_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3019 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_VirtualObject_ptr {
        pointer_traits_8c7c::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_9441 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_FunctionTypeFeedback {
        pointer_traits_7886::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_59a8 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_const_u8_ptr {
        pointer_traits_651d::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_85c1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_const_u16_ptr {
        pointer_traits_036e::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b199 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_vector_usize {
        pointer_traits_08fd::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_4519 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_418c { pointer_traits_34ad::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_9483 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_u32 {
        pointer_traits_pair_const_usize_u32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_91d1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_Global_Context {
        pointer_traits_baae::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_d621 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_Cancelable_ptr {
        pointer_traits_42a9::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_d206 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_void_ptr {
        pointer_traits_pair_const_usize_void_ptr_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_92f7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_JSDispatchHandle_u32 {
        pointer_traits_65be::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_40d1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_ThreadId_3104 {
        pointer_traits_3f21::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_4ede {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_6c8f { pointer_traits_66c4::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_7f9e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Builtin_c3f5 {
        pointer_traits_53da::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_49b6 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Builtin_CallProbabilities {
        pointer_traits_fa3b::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_56fe {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Builtin_u32 {
        pointer_traits_pair_const_Builtin_u32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_a8ad {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_f37d { pointer_traits_9e1c::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_be2e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Handle_HeapObject_usize {
        pointer_traits_dcc6::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_832a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_0776 { pointer_traits_bae2::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_4139 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_1640 { pointer_traits_f002::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_b739 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_b3e6 { pointer_traits_923f::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_3f67 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_c629 { pointer_traits_b336::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_d6da {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_58c7 { pointer_traits_3eda::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_9e4c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_24f3 { pointer_traits_a7b0::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_e778 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_3980 { pointer_traits_527a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_497e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Scope_ptr_i32 {
        pointer_traits_pair_const_Scope_ptr_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b3cb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_82de { pointer_traits_2f18::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_3c02 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_0cf4 { pointer_traits_792a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_2b09 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_e8fa { pointer_traits_a3e1::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_f710 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_1c35 { pointer_traits_f71e::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_29ba {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Tagged_Map_7408 {
        pointer_traits_21ab::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_6e72 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Node_ptr_bool {
        pointer_traits_pair_const_Node_ptr_bool_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_d7dc {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Node_ptr_i32 {
        pointer_traits_pair_const_Node_ptr_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_2f5d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Node_ptr_e8ba {
        pointer_traits_da9d::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_c1a6 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_454e { pointer_traits_43ae::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_b12c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_RpoNumber_2ac4 {
        pointer_traits_9946::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_3a7d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_OpIndex_99ac {
        pointer_traits_7c1a::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_f53e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_OpIndex_dd4e {
        pointer_traits_92e2::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_52a1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_OpIndex_PackNode_ptr {
        pointer_traits_3a96::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_213d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 {
        pointer_traits_pair_const_OpIndex_BaseData_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_9ceb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_df50 { pointer_traits_8898::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_78e1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_70af { pointer_traits_b268::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_9cec {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_5713 { pointer_traits_a319::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_c569 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_01e1 { pointer_traits_616d::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_0d47 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_9265 { pointer_traits_5413::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_356f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_7c56 { pointer_traits_795a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_61cd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_c823 { pointer_traits_ee9a::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_ec4b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_90cb { pointer_traits_a6f7::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_b1e8 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_String16_041c {
        pointer_traits_6d06::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_1028 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_String16_50e4 {
        pointer_traits_b754::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_9450 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_String16_unordered_set_i32 {
        pointer_traits_f8ca::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_8b84 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_String16_vector_i32 {
        pointer_traits_b77b::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_e671 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_String16_011b {
        pointer_traits_fffc::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_864f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_d8d8 { pointer_traits_8bfa::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_cabf {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_void_ptr_43a2 {
        pointer_traits_be7a::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_2f3f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_void_ptr_usize_3db30 {
        __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b521 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_d12a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_e681 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_cb27::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_c8ec {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_0910::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_787a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_083d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_3ee7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_4d51::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_bc4e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_d11f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_1cae {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_18b6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_b99c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_0e43::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_60f5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_7d72::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_a046 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_ece2::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_8e44 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_2898::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_bea4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_3431::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_e611 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_1686::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_95a2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_beac::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_36d3 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_88c8::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_4519 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_46a2::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_d621 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_ac7d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_40d1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_0646::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_49b6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_5206::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_4139 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_e3ed::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_3f67 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_985d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_d6da {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_1d7e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_9e4c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_bdd4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_e778 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_67bc::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_0150 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_29f6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_59c7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_0092::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_3c02 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_7535::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_3a7d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_846e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_f53e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_ba9d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_52a1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_7d0b::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_213d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_64cc::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_c569 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_273b::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_0d47 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_004f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_356f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_ae29::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_61cd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_c3f5::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_e278 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_278c::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_ec4b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_2d35::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_b1e8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_d951::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_e671 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_f6bd::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_864f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_b114::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_544d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_0399::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_fc4e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_57ce::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_cabf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_47a0::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_2f3f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_9f2a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_1cae {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __hash_map_iterator_49b6 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __hash_map_iterator_e778 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __hash_map_iterator_0d47 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __hash_map_iterator_ec4b {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3ee7_ref(__x: __hash_map_iterator_3ee7, __y: __hash_map_iterator_3ee7) -> bool {
    op_eq___hash_iterator_4d51_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b199_ref(__x: __hash_map_iterator_b199, __y: __hash_map_iterator_b199) -> bool {
    op_eq___hash_iterator_00db_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b12c_ref(__x: __hash_map_iterator_b12c, __y: __hash_map_iterator_b12c) -> bool {
    op_eq___hash_iterator_2436_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_4f70_ref(__x: __hash_map_iterator_4f70, __y: __hash_map_iterator_4f70) -> bool {
    op_eq___hash_iterator_4b7d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_40ce_ref(__x: __hash_map_iterator_40ce, __y: __hash_map_iterator_40ce) -> bool {
    op_eq___hash_iterator_92bd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_c825_ref(__x: __hash_map_iterator_c825, __y: __hash_map_iterator_c825) -> bool {
    op_eq___hash_iterator_feec_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d621_ref(__x: __hash_map_iterator_d621, __y: __hash_map_iterator_d621) -> bool {
    op_eq___hash_iterator_ac7d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3137_ref(__x: __hash_map_iterator_3137, __y: __hash_map_iterator_3137) -> bool {
    op_eq___hash_iterator_0794_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2069_ref(__x: __hash_map_iterator_2069, __y: __hash_map_iterator_2069) -> bool {
    op_eq___hash_iterator_535a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_56fe_ref(__x: __hash_map_iterator_56fe, __y: __hash_map_iterator_56fe) -> bool {
    op_eq___hash_iterator_af18_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_02f6_ref(__x: __hash_map_iterator_02f6, __y: __hash_map_iterator_02f6) -> bool {
    op_eq___hash_iterator_4965_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_61cd_ref(__x: __hash_map_iterator_61cd, __y: __hash_map_iterator_61cd) -> bool {
    op_eq___hash_iterator_c3f5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_6a78_ref(__x: __hash_map_iterator_6a78, __y: __hash_map_iterator_6a78) -> bool {
    op_eq___hash_iterator_10a3_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_1cae_ref(__x: __hash_map_iterator_1cae, __y: __hash_map_iterator_1cae) -> bool {
    op_eq___hash_iterator_18b6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d6da_ref(__x: __hash_map_iterator_d6da, __y: __hash_map_iterator_d6da) -> bool {
    op_eq___hash_iterator_1d7e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_4ede_ref(__x: __hash_map_iterator_4ede, __y: __hash_map_iterator_4ede) -> bool {
    op_eq___hash_iterator_5b61_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_356f_ref(__x: __hash_map_iterator_356f, __y: __hash_map_iterator_356f) -> bool {
    op_eq___hash_iterator_ae29_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_7f9e_ref(__x: __hash_map_iterator_7f9e, __y: __hash_map_iterator_7f9e) -> bool {
    op_eq___hash_iterator_7341_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_49b6_ref(__x: __hash_map_iterator_49b6, __y: __hash_map_iterator_49b6) -> bool {
    op_eq___hash_iterator_5206_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_f710_ref(__x: __hash_map_iterator_f710, __y: __hash_map_iterator_f710) -> bool {
    op_eq___hash_iterator_9128_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_8b84_ref(__x: __hash_map_iterator_8b84, __y: __hash_map_iterator_8b84) -> bool {
    op_eq___hash_iterator_5359_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e611_ref(__x: __hash_map_iterator_e611, __y: __hash_map_iterator_e611) -> bool {
    op_eq___hash_iterator_1686_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9e4c_ref(__x: __hash_map_iterator_9e4c, __y: __hash_map_iterator_9e4c) -> bool {
    op_eq___hash_iterator_bdd4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9ceb_ref(__x: __hash_map_iterator_9ceb, __y: __hash_map_iterator_9ceb) -> bool {
    op_eq___hash_iterator_68a5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2f3f_ref(__x: __hash_map_iterator_2f3f, __y: __hash_map_iterator_2f3f) -> bool {
    op_eq___hash_iterator_9f2a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_59c7_ref(__x: __hash_map_iterator_59c7, __y: __hash_map_iterator_59c7) -> bool {
    op_eq___hash_iterator_0092_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b1e8_ref(__x: __hash_map_iterator_b1e8, __y: __hash_map_iterator_b1e8) -> bool {
    op_eq___hash_iterator_d951_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_4139_ref(__x: __hash_map_iterator_4139, __y: __hash_map_iterator_4139) -> bool {
    op_eq___hash_iterator_e3ed_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_52a1_ref(__x: __hash_map_iterator_52a1, __y: __hash_map_iterator_52a1) -> bool {
    op_eq___hash_iterator_7d0b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_0792_ref(__x: __hash_map_iterator_0792, __y: __hash_map_iterator_0792) -> bool {
    op_eq___hash_iterator_5304_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_40d1_ref(__x: __hash_map_iterator_40d1, __y: __hash_map_iterator_40d1) -> bool {
    op_eq___hash_iterator_0646_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_91d1_ref(__x: __hash_map_iterator_91d1, __y: __hash_map_iterator_91d1) -> bool {
    op_eq___hash_iterator_b055_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b99c_ref(__x: __hash_map_iterator_b99c, __y: __hash_map_iterator_b99c) -> bool {
    op_eq___hash_iterator_0e43_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3019_ref(__x: __hash_map_iterator_3019, __y: __hash_map_iterator_3019) -> bool {
    op_eq___hash_iterator_b0c5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_c1a6_ref(__x: __hash_map_iterator_c1a6, __y: __hash_map_iterator_c1a6) -> bool {
    op_eq___hash_iterator_60ae_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_01be_ref(__x: __hash_map_iterator_01be, __y: __hash_map_iterator_01be) -> bool {
    op_eq___hash_iterator_5bba_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3996_ref(__x: __hash_map_iterator_3996, __y: __hash_map_iterator_3996) -> bool {
    op_eq___hash_iterator_e31d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_f53e_ref(__x: __hash_map_iterator_f53e, __y: __hash_map_iterator_f53e) -> bool {
    op_eq___hash_iterator_ba9d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_652a_ref(__x: __hash_map_iterator_652a, __y: __hash_map_iterator_652a) -> bool {
    op_eq___hash_iterator_9a5f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2c2b_ref(__x: __hash_map_iterator_2c2b, __y: __hash_map_iterator_2c2b) -> bool {
    op_eq___hash_iterator_598b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_5637_ref(__x: __hash_map_iterator_5637, __y: __hash_map_iterator_5637) -> bool {
    op_eq___hash_iterator_36ff_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9cec_ref(__x: __hash_map_iterator_9cec, __y: __hash_map_iterator_9cec) -> bool {
    op_eq___hash_iterator_d2b8_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_19fa_ref(__x: __hash_map_iterator_19fa, __y: __hash_map_iterator_19fa) -> bool {
    op_eq___hash_iterator_a716_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_f1dd_ref(__x: __hash_map_iterator_f1dd, __y: __hash_map_iterator_f1dd) -> bool {
    op_eq___hash_iterator_f489_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_1028_ref(__x: __hash_map_iterator_1028, __y: __hash_map_iterator_1028) -> bool {
    op_eq___hash_iterator_b7d4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3f67_ref(__x: __hash_map_iterator_3f67, __y: __hash_map_iterator_3f67) -> bool {
    op_eq___hash_iterator_985d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_a046_ref(__x: __hash_map_iterator_a046, __y: __hash_map_iterator_a046) -> bool {
    op_eq___hash_iterator_ece2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d206_ref(__x: __hash_map_iterator_d206, __y: __hash_map_iterator_d206) -> bool {
    op_eq___hash_iterator_629a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9450_ref(__x: __hash_map_iterator_9450, __y: __hash_map_iterator_9450) -> bool {
    op_eq___hash_iterator_3c75_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_fc4e_ref(__x: __hash_map_iterator_fc4e, __y: __hash_map_iterator_fc4e) -> bool {
    op_eq___hash_iterator_57ce_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_bea4_ref(__x: __hash_map_iterator_bea4, __y: __hash_map_iterator_bea4) -> bool {
    op_eq___hash_iterator_3431_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b521_ref(__x: __hash_map_iterator_b521, __y: __hash_map_iterator_b521) -> bool {
    op_eq___hash_iterator_d12a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e671_ref(__x: __hash_map_iterator_e671, __y: __hash_map_iterator_e671) -> bool {
    op_eq___hash_iterator_f6bd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_78e1_ref(__x: __hash_map_iterator_78e1, __y: __hash_map_iterator_78e1) -> bool {
    op_eq___hash_iterator_d0d2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b3cb_ref(__x: __hash_map_iterator_b3cb, __y: __hash_map_iterator_b3cb) -> bool {
    op_eq___hash_iterator_621f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_29ba_ref(__x: __hash_map_iterator_29ba, __y: __hash_map_iterator_29ba) -> bool {
    op_eq___hash_iterator_d6f5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d7dc_ref(__x: __hash_map_iterator_d7dc, __y: __hash_map_iterator_d7dc) -> bool {
    op_eq___hash_iterator_29a7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_ba50_ref(__x: __hash_map_iterator_ba50, __y: __hash_map_iterator_ba50) -> bool {
    op_eq___hash_iterator_4955_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3ef5_ref(__x: __hash_map_iterator_3ef5, __y: __hash_map_iterator_3ef5) -> bool {
    op_eq___hash_iterator_6ffe_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2b09_ref(__x: __hash_map_iterator_2b09, __y: __hash_map_iterator_2b09) -> bool {
    op_eq___hash_iterator_7d6d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_a4a9_ref(__x: __hash_map_iterator_a4a9, __y: __hash_map_iterator_a4a9) -> bool {
    op_eq___hash_iterator_22bc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2f15_ref(__x: __hash_map_iterator_2f15, __y: __hash_map_iterator_2f15) -> bool {
    op_eq___hash_iterator_d41a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_0ce7_ref(__x: __hash_map_iterator_0ce7, __y: __hash_map_iterator_0ce7) -> bool {
    op_eq___hash_iterator_2618_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e681_ref(__x: __hash_map_iterator_e681, __y: __hash_map_iterator_e681) -> bool {
    op_eq___hash_iterator_cb27_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3599_ref(__x: __hash_map_iterator_3599, __y: __hash_map_iterator_3599) -> bool {
    op_eq___hash_iterator_75f2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_92f7_ref(__x: __hash_map_iterator_92f7, __y: __hash_map_iterator_92f7) -> bool {
    op_eq___hash_iterator_ffdf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_be2e_ref(__x: __hash_map_iterator_be2e, __y: __hash_map_iterator_be2e) -> bool {
    op_eq___hash_iterator_7b5b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_787a_ref(__x: __hash_map_iterator_787a, __y: __hash_map_iterator_787a) -> bool {
    op_eq___hash_iterator_083d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e778_ref(__x: __hash_map_iterator_e778, __y: __hash_map_iterator_e778) -> bool {
    op_eq___hash_iterator_67bc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_85c1_ref(__x: __hash_map_iterator_85c1, __y: __hash_map_iterator_85c1) -> bool {
    op_eq___hash_iterator_6a6c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e6ec_ref(__x: __hash_map_iterator_e6ec, __y: __hash_map_iterator_e6ec) -> bool {
    op_eq___hash_iterator_db80_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_fa90_ref(__x: __hash_map_iterator_fa90, __y: __hash_map_iterator_fa90) -> bool {
    op_eq___hash_iterator_29c7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_59a8_ref(__x: __hash_map_iterator_59a8, __y: __hash_map_iterator_59a8) -> bool {
    op_eq___hash_iterator_af9e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_65f4_ref(__x: __hash_map_iterator_65f4, __y: __hash_map_iterator_65f4) -> bool {
    op_eq___hash_iterator_b9d3_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_95a2_ref(__x: __hash_map_iterator_95a2, __y: __hash_map_iterator_95a2) -> bool {
    op_eq___hash_iterator_beac_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_36d3_ref(__x: __hash_map_iterator_36d3, __y: __hash_map_iterator_36d3) -> bool {
    op_eq___hash_iterator_88c8_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_41e0_ref(__x: __hash_map_iterator_41e0, __y: __hash_map_iterator_41e0) -> bool {
    op_eq___hash_iterator_7f98_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_864f_ref(__x: __hash_map_iterator_864f, __y: __hash_map_iterator_864f) -> bool {
    op_eq___hash_iterator_b114_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d003_ref(__x: __hash_map_iterator_d003, __y: __hash_map_iterator_d003) -> bool {
    op_eq___hash_iterator_7e3c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3260_ref(__x: __hash_map_iterator_3260, __y: __hash_map_iterator_3260) -> bool {
    op_eq___hash_iterator_2039_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9483_ref(__x: __hash_map_iterator_9483, __y: __hash_map_iterator_9483) -> bool {
    op_eq___hash_iterator_966a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_a8ad_ref(__x: __hash_map_iterator_a8ad, __y: __hash_map_iterator_a8ad) -> bool {
    op_eq___hash_iterator_5207_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_ec4b_ref(__x: __hash_map_iterator_ec4b, __y: __hash_map_iterator_ec4b) -> bool {
    op_eq___hash_iterator_2d35_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e278_ref(__x: __hash_map_iterator_e278, __y: __hash_map_iterator_e278) -> bool {
    op_eq___hash_iterator_278c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3a7d_ref(__x: __hash_map_iterator_3a7d, __y: __hash_map_iterator_3a7d) -> bool {
    op_eq___hash_iterator_846e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_0d47_ref(__x: __hash_map_iterator_0d47, __y: __hash_map_iterator_0d47) -> bool {
    crate::src::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_cabf_ref(__x: __hash_map_iterator_cabf, __y: __hash_map_iterator_cabf) -> bool {
    op_eq___hash_iterator_47a0_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_4519_ref(__x: __hash_map_iterator_4519, __y: __hash_map_iterator_4519) -> bool {
    op_eq___hash_iterator_46a2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_c569_ref(__x: __hash_map_iterator_c569, __y: __hash_map_iterator_c569) -> bool {
    op_eq___hash_iterator_273b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_2f5d_ref(__x: __hash_map_iterator_2f5d, __y: __hash_map_iterator_2f5d) -> bool {
    op_eq___hash_iterator_65d5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_f650_ref(__x: __hash_map_iterator_f650, __y: __hash_map_iterator_f650) -> bool {
    op_eq___hash_iterator_d34d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_0150, __y: __hash_map_iterator_0150) -> bool {
    op_eq___hash_iterator_29f6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b739_ref(__x: __hash_map_iterator_b739, __y: __hash_map_iterator_b739) -> bool {
    op_eq___hash_iterator_c3e7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_60f5_ref(__x: __hash_map_iterator_60f5, __y: __hash_map_iterator_60f5) -> bool {
    op_eq___hash_iterator_7d72_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_544d_ref(__x: __hash_map_iterator_544d, __y: __hash_map_iterator_544d) -> bool {
    op_eq___hash_iterator_0399_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_fcba_ref(__x: __hash_map_iterator_fcba, __y: __hash_map_iterator_fcba) -> bool {
    op_eq___hash_iterator_4b33_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_3c02_ref(__x: __hash_map_iterator_3c02, __y: __hash_map_iterator_3c02) -> bool {
    op_eq___hash_iterator_7535_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_497e_ref(__x: __hash_map_iterator_497e, __y: __hash_map_iterator_497e) -> bool {
    op_eq___hash_iterator_7868_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_78b7_ref(__x: __hash_map_iterator_78b7, __y: __hash_map_iterator_78b7) -> bool {
    op_eq___hash_iterator_9b64_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_213d_ref(__x: __hash_map_iterator_213d, __y: __hash_map_iterator_213d) -> bool {
    op_eq___hash_iterator_64cc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_bc4e_ref(__x: __hash_map_iterator_bc4e, __y: __hash_map_iterator_bc4e) -> bool {
    op_eq___hash_iterator_d11f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_c8ec_ref(__x: __hash_map_iterator_c8ec, __y: __hash_map_iterator_c8ec) -> bool {
    op_eq___hash_iterator_0910_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_6e72_ref(__x: __hash_map_iterator_6e72, __y: __hash_map_iterator_6e72) -> bool {
    op_eq___hash_iterator_dec6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_9441_ref(__x: __hash_map_iterator_9441, __y: __hash_map_iterator_9441) -> bool {
    op_eq___hash_iterator_5e23_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_da83_ref(__x: __hash_map_iterator_da83, __y: __hash_map_iterator_da83) -> bool {
    op_eq___hash_iterator_6a5e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_8e44_ref(__x: __hash_map_iterator_8e44, __y: __hash_map_iterator_8e44) -> bool {
    op_eq___hash_iterator_2898_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_045e_ref(__x: __hash_map_iterator_045e, __y: __hash_map_iterator_045e) -> bool {
    op_eq___hash_iterator_24f7_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_61f2 {
    pub __i_: __hash_const_iterator_733b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_bbd7 {
    pub __i_: __hash_const_iterator_be68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_ff9a {
    pub __i_: __hash_const_iterator_1ca5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_cbdd {
    pub __i_: __hash_const_iterator_0c13,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_d820 {
    pub __i_: __hash_const_iterator_2b57,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_c9fb {
    pub __i_: __hash_const_iterator_5adf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_38d2 {
    pub __i_: __hash_const_iterator_cfdd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_2a0f {
    pub __i_: __hash_const_iterator_2fc8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_140f {
    pub __i_: __hash_const_iterator_6664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_fb8c {
    pub __i_: __hash_const_iterator_5a8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_d106 {
    pub __i_: __hash_const_iterator_19ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_a344 {
    pub __i_: __hash_const_iterator_139e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_map_const_iterator_e509_ae509 {
    pub __i_: __hash_const_iterator_cb1e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_9f4c {
    pub __i_: __hash_const_iterator_e486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_5a17 {
    pub __i_: __hash_const_iterator_66ba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_b577 {
    pub __i_: __hash_const_iterator_8b50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_8523 {
    pub __i_: __hash_const_iterator_7ff4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_61f5 {
    pub __i_: __hash_const_iterator_63c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_1441 {
    pub __i_: __hash_const_iterator_de52,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_b735 {
    pub __i_: __hash_const_iterator_cce5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_ffa0 {
    pub __i_: __hash_const_iterator_9a38,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_e643 {
    pub __i_: __hash_const_iterator_94d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_0c72 {
    pub __i_: __hash_const_iterator_17a9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_7373 {
    pub __i_: __hash_const_iterator_41b0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_724f {
    pub __i_: __hash_const_iterator_2347,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_d5db {
    pub __i_: __hash_const_iterator_20e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_3982 {
    pub __i_: __hash_const_iterator_9105,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_6406 {
    pub __i_: __hash_const_iterator_7ff2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_6f0a {
    pub __i_: __hash_const_iterator_ebed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_88bd {
    pub __i_: __hash_const_iterator_487a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_bbf4 {
    pub __i_: __hash_const_iterator_938d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_59bc {
    pub __i_: __hash_const_iterator_a524,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_map_const_iterator_e509_8e509 {
    pub __i_: __hash_const_iterator_edd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_4c48 {
    pub __i_: __hash_const_iterator_b480,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_6082 {
    pub __i_: __hash_const_iterator_4f6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_418a {
    pub __i_: __hash_const_iterator_6086,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_2a3f {
    pub __i_: __hash_const_iterator_850f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_7423 {
    pub __i_: __hash_const_iterator_ad72,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_174e {
    pub __i_: __hash_const_iterator_c6cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_3953 {
    pub __i_: __hash_const_iterator_6e96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_e01d {
    pub __i_: __hash_const_iterator_02ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_41ff {
    pub __i_: __hash_const_iterator_b4c0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_0f50 {
    pub __i_: __hash_const_iterator_0992,
}

impl __hash_map_const_iterator_7373 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_const_iterator_41b0::new() } }
}

impl __hash_map_const_iterator_61f2 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_733b) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_bbd7 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_be68) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_ff9a {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_1ca5) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_cbdd {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_0c13) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_d820 {
    #[inline]
    pub unsafe fn new___hash_const_iterator_2b57(__i: __hash_const_iterator_2b57) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_c9fb {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_5adf) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_38d2 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_cfdd) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_2a0f {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_2fc8) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_140f {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_6664) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_fb8c {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_5a8d) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_a344 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_139e) -> Self { Self { __i_: __i } }
}

impl __Cr___hash_map_const_iterator_e509_ae509 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_cb1e) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_9f4c {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_e486) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_b577 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_8b50) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_8523 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_7ff4) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_61f5 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_63c3) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_1441 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_de52) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_b735 {
    #[inline]
    pub unsafe fn new___hash_const_iterator_cce5(__i: __hash_const_iterator_cce5) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_ffa0 {
    #[inline]
    pub unsafe fn new___hash_const_iterator_9a38(__i: __hash_const_iterator_9a38) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_e643 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_94d7) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_0c72 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_17a9) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_7373 {
    #[inline]
    pub unsafe fn new___hash_const_iterator_41b0(__i: __hash_const_iterator_41b0) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_1177 {
    #[inline]
    pub unsafe fn new___hash_const_iterator_d6d5(__i: __hash_const_iterator_d6d5) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_724f {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_2347) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_d5db {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_20e9) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_3982 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_9105) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_6406 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_7ff2) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_6f0a {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_ebed) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_88bd {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_487a) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_bbf4 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_938d) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_59bc {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_a524) -> Self { Self { __i_: __i } }
}

impl __Cr___hash_map_const_iterator_e509_8e509 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_edd3) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_4c48 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_b480) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_6082 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_4f6d) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_418a {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_6086) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_2a3f {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_850f) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_7423 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_ad72) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_174e {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_c6cd) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_3953 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_6e96) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_e01d {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_02ea) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_41ff {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_b4c0) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_0f50 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_0992) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_d106 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_0ce7) -> Self {
        Self { __i_: __hash_const_iterator_19ab::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_5a17 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_3996) -> Self {
        Self { __i_: __hash_const_iterator_66ba::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_b735 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_01be) -> Self {
        Self { __i_: __hash_const_iterator_cce5::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_ffa0 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_3019) -> Self {
        Self { __i_: __hash_const_iterator_9a38::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_bbd7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_Block_ptr_LoopInfo { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_cbdd {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_c9b4 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_140f {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_i32_vector_i32 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_0c72 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_u32_FunctionTypeFeedback { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_7373 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_usize_u32 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_1177 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_usize_usize { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_d5db {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_f37d { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_3982 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_c629 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_6406 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_24f3 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_6f0a {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_Sample_ptr_aadb { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_88bd {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_c714 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_bbf4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_b12d { self.__i_.op_deref() }
}

impl __Cr___hash_map_const_iterator_e509_8e509 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_Node_ptr_e8ba { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_4c48 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_OpIndex_99ac { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_6082 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_OpIndex_PackNode_ptr { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_3953 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_7c56 { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_e01d {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_4b1c { self.__i_.op_deref() }
}

impl __hash_map_const_iterator_61f2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_Block_ptr_IterationCount {
        pointer_traits_c405::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_bbd7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_Block_ptr_LoopInfo {
        pointer_traits_a73a::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_cbdd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_c9b4 { pointer_traits_6097::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_d820 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_i32 {
        pointer_traits_const_pair_const_i32_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_c9fb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_set_Builtin {
        pointer_traits_0256::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_38d2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_f71e { pointer_traits_e326::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_2a0f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_8970 { pointer_traits_6d72::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_fb8c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_3b35 { pointer_traits_7b58::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_a344 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_Global_Value {
        pointer_traits_1227::pointer_to(self.__i_.op_deref())
    }
}

impl __Cr___hash_map_const_iterator_e509_ae509 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_Constant {
        pointer_traits_65db::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_9f4c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_String16 {
        pointer_traits_e074::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_b577 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_pair_i32_i32_i32 {
        pointer_traits_4002::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_8523 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_u32 {
        pointer_traits_const_pair_const_u32_u32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_61f5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_usize_ptr {
        pointer_traits_56c9::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_1441 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_BranchHint {
        pointer_traits_e541::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_b735 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_State {
        pointer_traits_const_pair_const_u32_State_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_ffa0 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_VirtualObject_ptr {
        pointer_traits_0216::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_e643 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_BranchHintMap {
        pointer_traits_fb16::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_0c72 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_FunctionTypeFeedback {
        pointer_traits_cd44::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_7373 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_usize_u32 {
        pointer_traits_const_pair_const_usize_u32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_1177 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_usize_usize {
        pointer_traits_const_pair_const_usize_usize_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_724f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_Builtin_CallProbability {
        pointer_traits_93c0::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_88bd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_c714 { pointer_traits_2331::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_59bc {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_cfb2 { pointer_traits_dfea::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_418a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_OpIndex_ValueType {
        pointer_traits_81e5::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_7423 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_5713 { pointer_traits_548c::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_174e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_Bytecode_0f59 {
        pointer_traits_0a64::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_41ff {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_String16_unique_ptr_Value {
        pointer_traits_19d4::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_0f50 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_void_ptr_6be0 {
        pointer_traits_19c3::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_bbd7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_be68::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_cbdd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_0c13::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_140f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_6664::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __Cr___hash_map_const_iterator_e509_ae509 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_cb1e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_b577 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_8b50::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_0c72 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_17a9::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_7373 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_41b0::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_1177 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_d6d5::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_d5db {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_20e9::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_3982 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_9105::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_6406 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_7ff2::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_6f0a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_ebed::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_88bd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_487a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_bbf4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_938d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __Cr___hash_map_const_iterator_e509_8e509 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_edd3::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_4c48 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_b480::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_6082 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_4f6d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_3953 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_6e96::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_e01d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_02ea::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_b577 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_4c48_ref(
    __x: __hash_map_const_iterator_4c48,
    __y: __hash_map_const_iterator_4c48,
) -> bool {
    op_eq___hash_const_iterator_b480_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_a344_ref(
    __x: __hash_map_const_iterator_a344,
    __y: __hash_map_const_iterator_a344,
) -> bool {
    op_eq___hash_const_iterator_139e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_e01d_ref(
    __x: __hash_map_const_iterator_e01d,
    __y: __hash_map_const_iterator_e01d,
) -> bool {
    op_eq___hash_const_iterator_02ea_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_3982_ref(
    __x: __hash_map_const_iterator_3982,
    __y: __hash_map_const_iterator_3982,
) -> bool {
    op_eq___hash_const_iterator_9105_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_ff9a_ref(
    __x: __hash_map_const_iterator_ff9a,
    __y: __hash_map_const_iterator_ff9a,
) -> bool {
    op_eq___hash_const_iterator_1ca5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_e643_ref(
    __x: __hash_map_const_iterator_e643,
    __y: __hash_map_const_iterator_e643,
) -> bool {
    op_eq___hash_const_iterator_94d7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_1441_ref(
    __x: __hash_map_const_iterator_1441,
    __y: __hash_map_const_iterator_1441,
) -> bool {
    op_eq___hash_const_iterator_de52_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_7373_ref(
    __x: __hash_map_const_iterator_7373,
    __y: __hash_map_const_iterator_7373,
) -> bool {
    op_eq___hash_const_iterator_41b0_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_cbdd_ref(
    __x: __hash_map_const_iterator_cbdd,
    __y: __hash_map_const_iterator_cbdd,
) -> bool {
    op_eq___hash_const_iterator_0c13_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_bbd7_ref(
    __x: __hash_map_const_iterator_bbd7,
    __y: __hash_map_const_iterator_bbd7,
) -> bool {
    op_eq___hash_const_iterator_be68_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_0f50_ref(
    __x: __hash_map_const_iterator_0f50,
    __y: __hash_map_const_iterator_0f50,
) -> bool {
    op_eq___hash_const_iterator_0992_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_c9fb_ref(
    __x: __hash_map_const_iterator_c9fb,
    __y: __hash_map_const_iterator_c9fb,
) -> bool {
    op_eq___hash_const_iterator_5adf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_eq___hash_map_const_iterator_e509_ref___hash_map_c_f556e(
    __x: __Cr___hash_map_const_iterator_e509_ae509,
    __y: __Cr___hash_map_const_iterator_e509_ae509,
) -> bool {
    op_eq___hash_const_iterator_cb1e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_bbf4_ref(
    __x: __hash_map_const_iterator_bbf4,
    __y: __hash_map_const_iterator_bbf4,
) -> bool {
    op_eq___hash_const_iterator_938d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_2a0f_ref(
    __x: __hash_map_const_iterator_2a0f,
    __y: __hash_map_const_iterator_2a0f,
) -> bool {
    op_eq___hash_const_iterator_2fc8_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_8523_ref(
    __x: __hash_map_const_iterator_8523,
    __y: __hash_map_const_iterator_8523,
) -> bool {
    op_eq___hash_const_iterator_7ff4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_724f_ref(
    __x: __hash_map_const_iterator_724f,
    __y: __hash_map_const_iterator_724f,
) -> bool {
    op_eq___hash_const_iterator_2347_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_61f5_ref(
    __x: __hash_map_const_iterator_61f5,
    __y: __hash_map_const_iterator_61f5,
) -> bool {
    op_eq___hash_const_iterator_63c3_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_3953_ref(
    __x: __hash_map_const_iterator_3953,
    __y: __hash_map_const_iterator_3953,
) -> bool {
    op_eq___hash_const_iterator_6e96_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_59bc_ref(
    __x: __hash_map_const_iterator_59bc,
    __y: __hash_map_const_iterator_59bc,
) -> bool {
    op_eq___hash_const_iterator_a524_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_d820_ref(
    __x: __hash_map_const_iterator_d820,
    __y: __hash_map_const_iterator_d820,
) -> bool {
    op_eq___hash_const_iterator_2b57_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_61f2_ref(
    __x: __hash_map_const_iterator_61f2,
    __y: __hash_map_const_iterator_61f2,
) -> bool {
    op_eq___hash_const_iterator_733b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_41ff_ref(
    __x: __hash_map_const_iterator_41ff,
    __y: __hash_map_const_iterator_41ff,
) -> bool {
    op_eq___hash_const_iterator_b4c0_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_b577_ref(
    __x: __hash_map_const_iterator_b577,
    __y: __hash_map_const_iterator_b577,
) -> bool {
    op_eq___hash_const_iterator_8b50_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_eq___hash_map_const_iterator_e509_ref___hash_map_c_4ed41(
    __x: __Cr___hash_map_const_iterator_e509_8e509,
    __y: __Cr___hash_map_const_iterator_e509_8e509,
) -> bool {
    op_eq___hash_const_iterator_edd3_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_6f0a_ref(
    __x: __hash_map_const_iterator_6f0a,
    __y: __hash_map_const_iterator_6f0a,
) -> bool {
    op_eq___hash_const_iterator_ebed_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_88bd_ref(
    __x: __hash_map_const_iterator_88bd,
    __y: __hash_map_const_iterator_88bd,
) -> bool {
    op_eq___hash_const_iterator_487a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_9f4c_ref(
    __x: __hash_map_const_iterator_9f4c,
    __y: __hash_map_const_iterator_9f4c,
) -> bool {
    op_eq___hash_const_iterator_e486_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_d5db_ref(
    __x: __hash_map_const_iterator_d5db,
    __y: __hash_map_const_iterator_d5db,
) -> bool {
    op_eq___hash_const_iterator_20e9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_7423_ref(
    __x: __hash_map_const_iterator_7423,
    __y: __hash_map_const_iterator_7423,
) -> bool {
    op_eq___hash_const_iterator_ad72_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_6406_ref(
    __x: __hash_map_const_iterator_6406,
    __y: __hash_map_const_iterator_6406,
) -> bool {
    op_eq___hash_const_iterator_7ff2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_174e_ref(
    __x: __hash_map_const_iterator_174e,
    __y: __hash_map_const_iterator_174e,
) -> bool {
    op_eq___hash_const_iterator_c6cd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_140f_ref(
    __x: __hash_map_const_iterator_140f,
    __y: __hash_map_const_iterator_140f,
) -> bool {
    op_eq___hash_const_iterator_6664_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_b735_ref(
    __x: __hash_map_const_iterator_b735,
    __y: __hash_map_const_iterator_b735,
) -> bool {
    op_eq___hash_const_iterator_cce5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_fb8c_ref(
    __x: __hash_map_const_iterator_fb8c,
    __y: __hash_map_const_iterator_fb8c,
) -> bool {
    op_eq___hash_const_iterator_5a8d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_ffa0_ref(
    __x: __hash_map_const_iterator_ffa0,
    __y: __hash_map_const_iterator_ffa0,
) -> bool {
    op_eq___hash_const_iterator_9a38_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_1177_ref(
    __x: __hash_map_const_iterator_1177,
    __y: __hash_map_const_iterator_1177,
) -> bool {
    op_eq___hash_const_iterator_d6d5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_0c72_ref(
    __x: __hash_map_const_iterator_0c72,
    __y: __hash_map_const_iterator_0c72,
) -> bool {
    op_eq___hash_const_iterator_17a9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_38d2_ref(
    __x: __hash_map_const_iterator_38d2,
    __y: __hash_map_const_iterator_38d2,
) -> bool {
    op_eq___hash_const_iterator_cfdd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_6082_ref(
    __x: __hash_map_const_iterator_6082,
    __y: __hash_map_const_iterator_6082,
) -> bool {
    op_eq___hash_const_iterator_4f6d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_2a3f_ref(
    __x: __hash_map_const_iterator_2a3f,
    __y: __hash_map_const_iterator_2a3f,
) -> bool {
    op_eq___hash_const_iterator_850f_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Block_ptr_edf5 {
    pub __table_: __hash_table_1295,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Block_ptr_640b {
    pub __table_: __hash_table_0cf7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_LoadOp_ptr_bb07 {
    pub __table_: __hash_table_bdc2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_ab8d {
    pub __table_: __hash_table_5701,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_53e1 {
    pub __table_: __hash_table_f629,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_3226 {
    pub __table_: __hash_table_5c9d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_445e {
    pub __table_: __hash_table_2bfe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_8680 {
    pub __table_: __hash_table_35a9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_DeoptFrame_ptr_i32 {
    pub __table_: __hash_table_bb43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_b376 {
    pub __table_: __hash_table_d164,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_fc36 {
    pub __table_: __hash_table_cd96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_VirtualObject_ptr_i32 {
    pub __table_: __hash_table_4b63,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_9650 {
    pub __table_: __hash_table_1052,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_dce0 {
    pub __table_: __hash_table_2a24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_void_ptr_void_ptr_ptr {
    pub __table_: __hash_table_f48a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_void_ptr_605c {
    pub __table_: __hash_table_95f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_void_ptr_usize {
    pub __table_: __hash_table_d6d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_6e0e {
    pub __table_: __hash_table_4ac0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_i32 {
    pub __table_: __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_8315 {
    pub __table_: __hash_table_9b5e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_set_Builtin {
    pub __table_: __hash_table_bec4,
}

impl rt::Destroy for unordered_map_i32_set_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_set_Builtin) { unordered_map_i32_set_Builtin::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_shared_ptr_WasmWrapperHandle {
    pub __table_: __hash_table_88c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_shared_ptr_InjectedScript {
    pub __table_: __hash_table_d806,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_shared_ptr_InspectedContext {
    pub __table_: __hash_table_9c3e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_e97c {
    pub __table_: __hash_table_0ff6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_8649 {
    pub __table_: __hash_table_aa70,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_vector_i32 {
    pub __table_: __hash_table_e7d5,
}

impl rt::Destroy for unordered_map_i32_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_vector_i32) { unordered_map_i32_vector_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_ProfileStackTrace {
    pub __table_: __hash_table_11ef,
}

impl rt::Destroy for unordered_map_i32_ProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_ProfileStackTrace) {
        unordered_map_i32_ProfileStackTrace::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_vector_Sampler_ptr {
    pub __table_: __hash_table_aa25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_weak_ptr_AsyncStackTrace {
    pub __table_: __hash_table_5fe5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    pub __table_: __hash_table_749a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_usize {
    pub __table_: __hash_table_b105,
}

impl rt::Destroy for unordered_map_i32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_usize) { unordered_map_i32_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Global_Value {
    pub __table_: __hash_table_9597,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_a4c7 {
    pub __table_: __hash_table_7a35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_SmallVector_i32_32 {
    pub __table_: __hash_table_ff4b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_ScriptData {
    pub __table_: __hash_table_b5ba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Handle_Object {
    pub __table_: __hash_table_c7da,
}

impl rt::Destroy for unordered_map_i32_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Handle_Object) { unordered_map_i32_Handle_Object::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Handle_ScopeInfo {
    pub __table_: __hash_table_252c,
}

impl rt::Destroy for unordered_map_i32_Handle_ScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Handle_ScopeInfo) { unordered_map_i32_Handle_ScopeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Tagged_ScopeInfo {
    pub __table_: __hash_table_f5f8,
}

impl rt::Destroy for unordered_map_i32_Tagged_ScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_Tagged_ScopeInfo) { unordered_map_i32_Tagged_ScopeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Constant_58c4 {
    pub __table_: __hash_table_1b2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_a718 {
    pub __table_: __hash_table_ee0a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Node_ptr_6f58 {
    pub __table_: __hash_table_fd44,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_483c {
    pub __table_: __hash_table_1ed3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_Variable_3ca3 {
    pub __table_: __hash_table_ab3d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_String16 {
    pub __table_: __hash_table_efee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_i32_V8DebuggerId {
    pub __table_: __hash_table_2ec4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_isize_Node_ptr_dfcb {
    pub __table_: __hash_table_b6ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_pair_i32_i8_0fc6 {
    pub __table_: __hash_table_d300,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_pair_i32_i32_i32_f161 {
    pub __table_: __hash_table_4086,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_pair_isize_i8_38fc {
    pub __table_: __hash_table_ee5b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_i32 {
    pub __table_: __hash_table_1c7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_vector_Flag_ptr {
    pub __table_: __hash_table_101e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_Builtin {
    pub __table_: __hash_table_c338,
}

impl rt::Destroy for unordered_map_string_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_Builtin) { unordered_map_string_Builtin::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_InstanceType {
    pub __table_: __hash_table_4b22,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_c5d1 {
    pub __table_: __hash_table_a41f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_i32_hash_u32_6d8c {
    pub __table_: __hash_table_93fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_vector_u32 {
    pub __table_: __hash_table_1832,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_u32 {
    pub __table_: __hash_table_6d31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_usize_ptr {
    pub __table_: __hash_table_e274,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_BranchHint {
    pub __table_: __hash_table_b057,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_cdc7 {
    pub __table_: __hash_table_b91f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_5c9f {
    pub __table_: __hash_table_1a49,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_State_c79a {
    pub __table_: __hash_table_911c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_e1a2 {
    pub __table_: __hash_table_6f27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchHintInfo {
    pub __table_: __hash_table_44bf,
}

impl rt::Destroy for BranchHintInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintInfo) { BranchHintInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_FunctionTypeFeedback {
    pub __table_: __hash_table_12b4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_const_u8_ptr {
    pub __table_: __hash_table_5b26,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_const_u16_ptr {
    pub __table_: __hash_table_ac36,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_unique_ptr_i8_array {
    pub __table_: __hash_table_660f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_vector_usize {
    pub __table_: __hash_table_1382,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_weak_ptr_AsyncStackTrace {
    pub __table_: __hash_table_00f3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_u32 {
    pub __table_: __hash_table_0b07,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_u32_ContextHash {
    pub __table_: __hash_table_6b60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_Global_Context {
    pub __table_: __hash_table_707d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_Cancelable_ptr {
    pub __table_: __hash_table_7d97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_void_ptr {
    pub __table_: __hash_table_e94e,
}

impl rt::Destroy for unordered_map_usize_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_void_ptr) { unordered_map_usize_void_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_JSDispatchHandle_u32 {
    pub __table_: __hash_table_87dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_ThreadId_76b7 {
    pub __table_: __hash_table_cb22,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_BasePage_ptr_3855 {
    pub __table_: __hash_table_94d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Builtin_f708 {
    pub __table_: __hash_table_4976,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Builtin_CallProbabilities {
    pub __table_: __hash_table_1e0f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Builtin_u32 {
    pub __table_: __hash_table_1242,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProbabilities {
    pub __table_: __hash_table_9120,
}

impl rt::Destroy for CallProbabilities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProbabilities) { CallProbabilities::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Builtin_Cluster_ptr {
    pub __table_: __hash_table_03b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_9ed4 {
    pub __table_: __hash_table_2945,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_0420 {
    pub __table_: __hash_table_203c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Handle_Module_0548 {
    pub __table_: __hash_table_e190,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Handle_String__9318 {
    pub __table_: __hash_table_c9aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_InstanceType_fa78 {
    pub __table_: __hash_table_ef08,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Isolate_ptr_ab09 {
    pub __table_: __hash_table_a850,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Isolate_ptr_a0ef {
    pub __table_: __hash_table_497d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Isolate_ptr_PerIsolateDebugData {
    pub __table_: __hash_table_b4cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_MemoryChunk_ptr_0661 {
    pub __table_: __hash_table_43eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_MutablePage_ptr_55cf {
    pub __table_: __hash_table_2024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_MutablePage_ptr_d661 {
    pub __table_: __hash_table_6725,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Sample_ptr_unique_ptr_Sample {
    pub __table_: __hash_table_acd9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Scope_ptr_i32 {
    pub __table_: __hash_table_45ab,
}

impl rt::Destroy for unordered_map_Scope_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_Scope_ptr_i32) { unordered_map_Scope_ptr_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_FunctionSig_85d3 {
    pub __table_: __hash_table_e5af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_5a3f {
    pub __table_: __hash_table_070f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_bb03 {
    pub __table_: __hash_table_2a2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_b4e5 {
    pub __table_: __hash_table_2529,
}

impl rt::Destroy for unordered_map_b4e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_b4e5) { unordered_map_b4e5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_9342 {
    pub __table_: __hash_table_6326,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_31e9 {
    pub __table_: __hash_table_485b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Tagged_Map_b899 {
    pub __table_: __hash_table_bda6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_FeedbackSource_0edb {
    pub __table_: __hash_table_789d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_FrameStateInput_8047 {
    pub __table_: __hash_table_d59b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Node_ptr_bool_2f43 {
    pub __table_: __hash_table_6669,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Node_ptr_i32_78a0 {
    pub __table_: __hash_table_327a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Node_ptr_6cb6 {
    pub __table_: __hash_table_e1fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_e2e3 {
    pub __table_: __hash_table_4784,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_RpoNumber_8105 {
    pub __table_: __hash_table_5e05,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_OpIndex_a721 {
    pub __table_: __hash_table_1199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_OpIndex_88f0 {
    pub __table_: __hash_table_8204,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_OpIndex_17ef {
    pub __table_: __hash_table_fd5f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_OpIndex_BaseData_1ecf {
    pub __table_: __hash_table_212d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_OpIndex_5fec {
    pub __table_: __hash_table_d854,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_58b8 {
    pub __table_: __hash_table_c325,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_c887 {
    pub __table_: __hash_table_3ef3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_ValueNode_ptr_VirtualObject_ptr {
    pub __table_: __hash_table_240d,
}

impl rt::Destroy for unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_ValueNode_ptr_VirtualObject_ptr) {
        unordered_map_ValueNode_ptr_VirtualObject_ptr::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Bytecode_ba85 {
    pub __table_: __hash_table_03b1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_08be {
    pub __table_: __hash_table_5f4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_a457 {
    pub __table_: __hash_table_0bbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_NativeModule_ptr_9eca {
    pub __table_: __hash_table_c6ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_NativeModule_ptr_c2ff {
    pub __table_: __hash_table_1e69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_NativeModule_ptr_60a2 {
    pub __table_: __hash_table_16e8,
}

impl rt::Destroy for unordered_map_NativeModule_ptr_60a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_NativeModule_ptr_60a2) {
        unordered_map_NativeModule_ptr_60a2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_NativeModule_ptr_b21d {
    pub __table_: __hash_table_8b75,
}

impl rt::Destroy for unordered_map_NativeModule_ptr_b21d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_NativeModule_ptr_b21d) {
        unordered_map_NativeModule_ptr_b21d::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_8abc {
    pub __table_: __hash_table_0adc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_4913 {
    pub __table_: __hash_table_64e0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_ce82 {
    pub __table_: __hash_table_011e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_unique_ptr_Value {
    pub __table_: __hash_table_4568,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_unordered_set_i32 {
    pub __table_: __hash_table_377b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_vector_i32 {
    pub __table_: __hash_table_9ebc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_vector_pair_i32_i32 {
    pub __table_: __hash_table_3f4f,
}

impl rt::Destroy for unordered_map_String16_vector_pair_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_String16_vector_pair_i32_i32) {
        unordered_map_String16_vector_pair_i32_i32::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_String16_PropertyPreview_ptr {
    pub __table_: __hash_table_36f8,
}

impl rt::Destroy for unordered_map_String16_PropertyPreview_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_String16_PropertyPreview_ptr) {
        unordered_map_String16_PropertyPreview_ptr::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_b4ef {
    pub __table_: __hash_table_1af9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    pub __table_: __hash_table_fffa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    pub __table_: __hash_table_4873,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_void_ptr_c863 {
    pub __table_: __hash_table_9b45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_void_ptr_usize {
    pub __table_: __hash_table_d3be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_void_ptr_SerializerReference {
    pub __table_: __hash_table_7b12,
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_f629::new() } }
}

impl unordered_map_3226 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5c9d::new() } }
}

impl unordered_map_445e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2bfe::new() } }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_bb43::new() } }
}

impl unordered_map_b376 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d164::new() } }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4b63::new() } }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1052::new() } }
}

impl unordered_map_dce0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2a24::new() } }
}

impl unordered_map_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_f48a::new() } }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_95f8::new() } }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d6d7::new() } }
}

impl unordered_map_6e0e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4ac0::new() } }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_89cd::new() } }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9b5e::new() } }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_bec4::new() } }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_88c8::new() } }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d806::new() } }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9c3e::new() } }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0ff6::new() } }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_aa70::new() } }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_e7d5::new() } }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_11ef::new() } }
}

impl unordered_map_i32_vector_Sampler_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_aa25::new() } }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5fe5::new() } }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_749a::new() } }
}

impl unordered_map_i32_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b105::new() } }
}

impl unordered_map_i32_Global_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9597::new() } }
}

impl unordered_map_i32_SmallVector_i32_32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ff4b::new() } }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b5ba::new() } }
}

impl unordered_map_i32_Handle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_c7da::new() } }
}

impl unordered_map_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_252c::new() } }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_f5f8::new() } }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_efee::new() } }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2ec4::new() } }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4086::new() } }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1c7b::new() } }
}

impl unordered_map_string_vector_Flag_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_101e::new() } }
}

impl unordered_map_string_Builtin {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_c338::new() } }
}

impl unordered_map_string_InstanceType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4b22::new() } }
}

impl unordered_map_u32_vector_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1832::new() } }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6d31::new() } }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_e274::new() } }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b057::new() } }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_44bf::new() } }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_12b4::new() } }
}

impl unordered_map_usize_const_u8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5b26::new() } }
}

impl unordered_map_usize_const_u16_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ac36::new() } }
}

impl unordered_map_usize_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_660f::new() } }
}

impl unordered_map_usize_vector_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1382::new() } }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_00f3::new() } }
}

impl unordered_map_usize_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0b07::new() } }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6b60::new() } }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_707d::new() } }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_7d97::new() } }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_e94e::new() } }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_87dd::new() } }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_cb22::new() } }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_94d4::new() } }
}

impl unordered_map_Builtin_f708 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4976::new() } }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1e0f::new() } }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1242::new() } }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9120::new() } }
}

impl unordered_map_Builtin_Cluster_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_03b9::new() } }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2945::new() } }
}

impl unordered_map_0420 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_203c::new() } }
}

impl unordered_map_InstanceType_fa78 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ef08::new() } }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_a850::new() } }
}

impl unordered_map_Isolate_ptr_a0ef {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_497d::new() } }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b4cd::new() } }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_43eb::new() } }
}

impl unordered_map_MutablePage_ptr_55cf {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2024::new() } }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6725::new() } }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_acd9::new() } }
}

impl unordered_map_Scope_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_45ab::new() } }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_070f::new() } }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2a2a::new() } }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2529::new() } }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6326::new() } }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_485b::new() } }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_bda6::new() } }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_240d::new() } }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_03b1::new() } }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5f4a::new() } }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0bbf::new() } }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_c6ac::new() } }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1e69::new() } }
}

impl unordered_map_NativeModule_ptr_60a2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_16e8::new() } }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_8b75::new() } }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0adc::new() } }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_64e0::new() } }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_011e::new() } }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4568::new() } }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_377b::new() } }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9ebc::new() } }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_3f4f::new() } }
}

impl unordered_map_String16_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_36f8::new() } }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1af9::new() } }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_fffa::new() } }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4873::new() } }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9b45::new() } }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d3be::new() } }
}

impl unordered_map_void_ptr_SerializerReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_7b12::new() } }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn __Cr_ctor_unordered_map_c5d1_ref_533b7(this: *mut Self, __u: *const Self) {
        __hash_table_a41f::__Cr_ctor___hash_table_a41f_ref_818f1(&raw mut (*this).__table_, &raw const (*__u).__table_);
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_bec4::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_e7d5::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_11ef::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn __Cr_ctor_unordered_map_c5d1_ref_68049(this: *mut Self, __u: *mut Self) {
        __hash_table_a41f::__Cr_ctor___hash_table_a41f_ref_9f043(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_b057::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_9120::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_6326::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_const_Block_ptr_edf5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1295::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Block_ptr_640b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0cf7::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bdc2::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_ab8d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5701::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_f629::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_3226 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5c9d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_445e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2bfe::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_8680 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_35a9::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bb43::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_b376 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d164::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_fc36 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_cd96::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4b63::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1052::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_dce0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2a24::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_f48a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d6d7::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_6e0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4ac0::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_89cd::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9b5e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bec4::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_88c8::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d806::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9c3e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0ff6::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_aa70::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_e7d5::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_11ef::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5fe5::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_749a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b105::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Global_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9597::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_a4c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_7a35::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_SmallVector_i32_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ff4b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b5ba::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c7da::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_252c::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_f5f8::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_483c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1ed3::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Variable_3ca3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ab3d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_efee::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2ec4::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4086::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1c7b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_vector_Flag_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_101e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c338::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_a41f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_vector_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1832::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6d31::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_e274::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b057::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_cdc7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b91f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_5c9f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1a49::dtor(&raw mut (*this).__table_); }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_44bf::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_12b4::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_const_u8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5b26::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_const_u16_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ac36::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_00f3::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0b07::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6b60::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_707d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_7d97::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_e94e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_87dd::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_cb22::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_94d4::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1e0f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1242::dtor(&raw mut (*this).__table_); }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9120::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Builtin_Cluster_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_03b9::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2945::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_0420 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_203c::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Handle_Module_0548 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_e190::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Handle_String__9318 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c9aa::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_a850::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Isolate_ptr_a0ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_497d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b4cd::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_43eb::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_MutablePage_ptr_55cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2024::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6725::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_acd9::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Scope_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_45ab::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_FunctionSig_85d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_e5af::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_070f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2a2a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2529::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6326::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_485b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bda6::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_789d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_FrameStateInput_8047 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d59b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Node_ptr_i32_78a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_327a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_e2e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4784::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_RpoNumber_8105 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5e05::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1199::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_88f0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_8204::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_fd5f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_212d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_5fec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d854::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_58b8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c325::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_3ef3::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_240d::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_03b1::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5f4a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0bbf::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c6ac::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1e69::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_60a2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_16e8::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_8b75::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0adc::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_64e0::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_011e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4568::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_377b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9ebc::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_3f4f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_String16_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_36f8::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1af9::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_fffa::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4873::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9b45::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d3be::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_SerializerReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_7b12::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_a41f::op_assign(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_88c8::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_11ef::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_44bf::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_3f4f::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
        ZoneAllocator_pair_const_OpIndex_PackNode_ptr::new_2d3b(*__hash_table_fd5f::__node_alloc_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_bdc2::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_9c3e::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_11ef::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_252c::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_6d31::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_7d97::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_Isolate_ptr_a0ef {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_497d::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_43eb::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_2a2a::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_fd5f::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_NativeModule_ptr_60a2 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_16e8::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_8b75::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_3f4f::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_4873::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_1052::size_const(&raw const (*this).__table_) }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_d6d7::size_const(&raw const (*this).__table_) }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_9c3e::size_const(&raw const (*this).__table_) }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_e7d5::size_const(&raw const (*this).__table_) }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_11ef::size_const(&raw const (*this).__table_) }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_4086::size_const(&raw const (*this).__table_) }
}

impl unordered_map_string_InstanceType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_4b22::size_const(&raw const (*this).__table_) }
}

impl unordered_map_u32_vector_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_1832::size_const(&raw const (*this).__table_) }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_6d31::size_const(&raw const (*this).__table_) }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_44bf::size_const(&raw const (*this).__table_) }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_12b4::size_const(&raw const (*this).__table_) }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_87dd::size_const(&raw const (*this).__table_) }
}

impl unordered_map_InstanceType_fa78 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_ef08::size_const(&raw const (*this).__table_) }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_a850::size_const(&raw const (*this).__table_) }
}

impl unordered_map_Isolate_ptr_a0ef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_497d::size_const(&raw const (*this).__table_) }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_b4cd::size_const(&raw const (*this).__table_) }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_acd9::size_const(&raw const (*this).__table_) }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_1199::size_const(&raw const (*this).__table_) }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_fd5f::size_const(&raw const (*this).__table_) }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_5f4a::size_const(&raw const (*this).__table_) }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_0bbf::size_const(&raw const (*this).__table_) }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_c6ac::size_const(&raw const (*this).__table_) }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_1e69::size_const(&raw const (*this).__table_) }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_8b75::size_const(&raw const (*this).__table_) }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_0adc::size_const(&raw const (*this).__table_) }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_64e0::size_const(&raw const (*this).__table_) }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_4568::size_const(&raw const (*this).__table_) }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_9b45::size_const(&raw const (*this).__table_) }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_b521 {
        __hash_map_iterator_b521::new(__hash_table_bb43::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_e681 {
        __hash_map_iterator_e681::new(__hash_table_4b63::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_c8ec {
        __hash_map_iterator_c8ec::new(__hash_table_95f8::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_787a {
        __hash_map_iterator_787a::new(__hash_table_d6d7::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_3ee7 {
        __hash_map_iterator_3ee7::new(__hash_table_9c3e::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_bc4e {
        __hash_map_iterator_bc4e::new(__hash_table_e7d5::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_1cae {
        __hash_map_iterator_1cae::new(__hash_table_11ef::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_b99c {
        __hash_map_iterator_b99c::new(__hash_table_5fe5::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Node_ptr_6f58 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_60f5 {
        __hash_map_iterator_60f5::new(__hash_table_fd44::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_a046 {
        __hash_map_iterator_a046::new(__hash_table_efee::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_isize_Node_ptr_dfcb {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_8e44 {
        __hash_map_iterator_8e44::new(__hash_table_b6ed::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_pair_i32_i8_0fc6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_bea4 {
        __hash_map_iterator_bea4::new(__hash_table_d300::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_pair_isize_i8_38fc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_e611 {
        __hash_map_iterator_e611::new(__hash_table_ee5b::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_95a2 {
        __hash_map_iterator_95a2::new(__hash_table_6d31::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_5c9f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_36d3 {
        __hash_map_iterator_36d3::new(__hash_table_1a49::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_4519 {
        __hash_map_iterator_4519::new(__hash_table_00f3::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_d621 {
        __hash_map_iterator_d621::new(__hash_table_7d97::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_40d1 {
        __hash_map_iterator_40d1::new(__hash_table_cb22::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_49b6 {
        __hash_map_iterator_49b6::new(__hash_table_1e0f::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_Handle_String__9318 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_4139 {
        __hash_map_iterator_4139::new(__hash_table_c9aa::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_3f67 {
        __hash_map_iterator_3f67::new(__hash_table_a850::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_9e4c {
        __hash_map_iterator_9e4c::new(__hash_table_b4cd::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_e778 {
        __hash_map_iterator_e778::new___hash_iterator_67bc(__hash_table_43eb::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_MutablePage_ptr_55cf {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_0150 {
        __hash_map_iterator_0150::new(__hash_table_2024::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_59c7 {
        __hash_map_iterator_59c7::new(__hash_table_6725::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_3c02 {
        __hash_map_iterator_3c02::new(__hash_table_070f::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_3a7d {
        __hash_map_iterator_3a7d::new(__hash_table_1199::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_88f0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_f53e {
        __hash_map_iterator_f53e::new(__hash_table_8204::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_52a1 {
        __hash_map_iterator_52a1::new(__hash_table_fd5f::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_213d {
        __hash_map_iterator_213d::new(__hash_table_212d::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_c569 {
        __hash_map_iterator_c569::new(__hash_table_5f4a::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_0d47 {
        __hash_map_iterator_0d47::new(__hash_table_0bbf::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_356f {
        __hash_map_iterator_356f::new(__hash_table_c6ac::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_61cd {
        __hash_map_iterator_61cd::new(__hash_table_1e69::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_e278 {
        __hash_map_iterator_e278::new(__hash_table_8b75::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_ec4b {
        __hash_map_iterator_ec4b::new(__hash_table_0adc::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_b1e8 {
        __hash_map_iterator_b1e8::new(__hash_table_64e0::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_e671 {
        __hash_map_iterator_e671::new(__hash_table_3f4f::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_864f {
        __hash_map_iterator_864f::new(__hash_table_1af9::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_544d {
        __hash_map_iterator_544d::new(__hash_table_fffa::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_fc4e {
        __hash_map_iterator_fc4e::new(__hash_table_4873::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_cabf {
        __hash_map_iterator_cabf::new(__hash_table_9b45::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_2f3f {
        __hash_map_iterator_2f3f::new(__hash_table_d3be::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3ef5 {
        __hash_map_iterator_3ef5::new(__hash_table_bdc2::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_ab8d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_4f70 {
        __hash_map_iterator_4f70::new(__hash_table_5701::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_3226 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_40ce {
        __hash_map_iterator_40ce::new(__hash_table_5c9d::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_8680 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_fa90 {
        __hash_map_iterator_fa90::new(__hash_table_35a9::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b521 {
        __hash_map_iterator_b521::new(__hash_table_bb43::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_b376 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_a4a9 {
        __hash_map_iterator_a4a9::new(__hash_table_d164::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e681 {
        __hash_map_iterator_e681::new(__hash_table_4b63::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_f650 {
        __hash_map_iterator_f650::new(__hash_table_1052::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_19fa {
        __hash_map_iterator_19fa::new(__hash_table_f48a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_c8ec {
        __hash_map_iterator_c8ec::new(__hash_table_95f8::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_787a {
        __hash_map_iterator_787a::new(__hash_table_d6d7::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2c2b {
        __hash_map_iterator_2c2b::new(__hash_table_9b5e::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_045e {
        __hash_map_iterator_045e::new(__hash_table_bec4::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_41e0 {
        __hash_map_iterator_41e0::new(__hash_table_d806::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3ee7 {
        __hash_map_iterator_3ee7::new(__hash_table_9c3e::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e6ec {
        __hash_map_iterator_e6ec::new(__hash_table_0ff6::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_652a {
        __hash_map_iterator_652a::new(__hash_table_aa70::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_bc4e {
        __hash_map_iterator_bc4e::new(__hash_table_e7d5::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_1cae {
        __hash_map_iterator_1cae::new(__hash_table_11ef::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_vector_Sampler_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3260 {
        __hash_map_iterator_3260::new(__hash_table_aa25::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b99c {
        __hash_map_iterator_b99c::new(__hash_table_5fe5::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_0ce7 {
        __hash_map_iterator_0ce7::new(__hash_table_749a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_a4c7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_65f4 {
        __hash_map_iterator_65f4::new(__hash_table_7a35::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_f1dd {
        __hash_map_iterator_f1dd::new(__hash_table_b5ba::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Handle_Object {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_78b7 {
        __hash_map_iterator_78b7::new(__hash_table_c7da::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_ba50 {
        __hash_map_iterator_ba50::new(__hash_table_252c::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3599 {
        __hash_map_iterator_3599::new(__hash_table_f5f8::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_a718 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_0792 {
        __hash_map_iterator_0792::new(__hash_table_ee0a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Node_ptr_6f58 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_60f5 {
        __hash_map_iterator_60f5::new(__hash_table_fd44::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_483c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2069 {
        __hash_map_iterator_2069::new(__hash_table_1ed3::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_Variable_3ca3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_da83 {
        __hash_map_iterator_da83::new(__hash_table_ab3d::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_a046 {
        __hash_map_iterator_a046::new(__hash_table_efee::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3996 {
        __hash_map_iterator_3996::new(__hash_table_2ec4::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_isize_Node_ptr_dfcb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_8e44 {
        __hash_map_iterator_8e44::new(__hash_table_b6ed::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_pair_i32_i8_0fc6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_bea4 {
        __hash_map_iterator_bea4::new(__hash_table_d300::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_pair_isize_i8_38fc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e611 {
        __hash_map_iterator_e611::new(__hash_table_ee5b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2f15 {
        __hash_map_iterator_2f15::new___hash_iterator_d41a(__hash_table_1c7b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_d003 {
        __hash_map_iterator_d003::new(__hash_table_a41f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_95a2 {
        __hash_map_iterator_95a2::new(__hash_table_6d31::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3137 {
        __hash_map_iterator_3137::new(__hash_table_e274::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_cdc7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_02f6 {
        __hash_map_iterator_02f6::new(__hash_table_b91f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_5c9f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_36d3 {
        __hash_map_iterator_36d3::new(__hash_table_1a49::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_01be {
        __hash_map_iterator_01be::new(__hash_table_911c::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3019 {
        __hash_map_iterator_3019::new(__hash_table_6f27::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9441 {
        __hash_map_iterator_9441::new(__hash_table_12b4::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_const_u8_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_59a8 {
        __hash_map_iterator_59a8::new(__hash_table_5b26::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_const_u16_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_85c1 {
        __hash_map_iterator_85c1::new(__hash_table_ac36::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_6a78 {
        __hash_map_iterator_6a78::new(__hash_table_660f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_vector_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b199 {
        __hash_map_iterator_b199::new(__hash_table_1382::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_4519 {
        __hash_map_iterator_4519::new(__hash_table_00f3::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9483 {
        __hash_map_iterator_9483::new(__hash_table_0b07::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_91d1 {
        __hash_map_iterator_91d1::new(__hash_table_707d::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_d621 {
        __hash_map_iterator_d621::new(__hash_table_7d97::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_d206 {
        __hash_map_iterator_d206::new(__hash_table_e94e::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_92f7 {
        __hash_map_iterator_92f7::new(__hash_table_87dd::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_40d1 {
        __hash_map_iterator_40d1::new(__hash_table_cb22::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_4ede {
        __hash_map_iterator_4ede::new(__hash_table_94d4::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Builtin_f708 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_7f9e {
        __hash_map_iterator_7f9e::new(__hash_table_4976::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_49b6 {
        __hash_map_iterator_49b6::new(__hash_table_1e0f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_56fe {
        __hash_map_iterator_56fe::new(__hash_table_1242::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_a8ad {
        __hash_map_iterator_a8ad::new(__hash_table_2945::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_0420 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_be2e {
        __hash_map_iterator_be2e::new(__hash_table_203c::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Handle_String__9318 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_4139 {
        __hash_map_iterator_4139::new(__hash_table_c9aa::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_InstanceType_fa78 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b739 {
        __hash_map_iterator_b739::new(__hash_table_ef08::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3f67 {
        __hash_map_iterator_3f67::new(__hash_table_a850::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9e4c {
        __hash_map_iterator_9e4c::new(__hash_table_b4cd::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e778 {
        __hash_map_iterator_e778::new___hash_iterator_67bc(__hash_table_43eb::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_MutablePage_ptr_55cf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_0150 {
        __hash_map_iterator_0150::new(__hash_table_2024::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_59c7 {
        __hash_map_iterator_59c7::new(__hash_table_6725::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Scope_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_497e {
        __hash_map_iterator_497e::new(__hash_table_45ab::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_FunctionSig_85d3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b3cb {
        __hash_map_iterator_b3cb::new(__hash_table_e5af::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3c02 {
        __hash_map_iterator_3c02::new(__hash_table_070f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2b09 {
        __hash_map_iterator_2b09::new(__hash_table_2a2a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_f710 {
        __hash_map_iterator_f710::new(__hash_table_485b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_29ba {
        __hash_map_iterator_29ba::new(__hash_table_bda6::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Node_ptr_bool_2f43 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_6e72 {
        __hash_map_iterator_6e72::new(__hash_table_6669::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Node_ptr_i32_78a0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_d7dc {
        __hash_map_iterator_d7dc::new(__hash_table_327a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2f5d {
        __hash_map_iterator_2f5d::new(__hash_table_e1fc::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_e2e3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_c1a6 {
        __hash_map_iterator_c1a6::new(__hash_table_4784::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_RpoNumber_8105 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b12c {
        __hash_map_iterator_b12c::new(__hash_table_5e05::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_3a7d {
        __hash_map_iterator_3a7d::new(__hash_table_1199::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_88f0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_f53e {
        __hash_map_iterator_f53e::new(__hash_table_8204::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_52a1 {
        __hash_map_iterator_52a1::new(__hash_table_fd5f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_213d {
        __hash_map_iterator_213d::new(__hash_table_212d::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_58b8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9ceb {
        __hash_map_iterator_9ceb::new(__hash_table_c325::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_78e1 {
        __hash_map_iterator_78e1::new(__hash_table_3ef3::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9cec {
        __hash_map_iterator_9cec::new(__hash_table_240d::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_fcba {
        __hash_map_iterator_fcba::new(__hash_table_03b1::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_c569 {
        __hash_map_iterator_c569::new(__hash_table_5f4a::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_0d47 {
        __hash_map_iterator_0d47::new(__hash_table_0bbf::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_356f {
        __hash_map_iterator_356f::new(__hash_table_c6ac::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_61cd {
        __hash_map_iterator_61cd::new(__hash_table_1e69::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e278 {
        __hash_map_iterator_e278::new(__hash_table_8b75::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_ec4b {
        __hash_map_iterator_ec4b::new(__hash_table_0adc::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b1e8 {
        __hash_map_iterator_b1e8::new(__hash_table_64e0::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_1028 {
        __hash_map_iterator_1028::new(__hash_table_011e::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_5637 {
        __hash_map_iterator_5637::new(__hash_table_4568::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_9450 {
        __hash_map_iterator_9450::new(__hash_table_377b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_8b84 {
        __hash_map_iterator_8b84::new(__hash_table_9ebc::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e671 {
        __hash_map_iterator_e671::new(__hash_table_3f4f::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_String16_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_c825 {
        __hash_map_iterator_c825::new(__hash_table_36f8::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_864f {
        __hash_map_iterator_864f::new(__hash_table_1af9::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_544d {
        __hash_map_iterator_544d::new(__hash_table_fffa::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_fc4e {
        __hash_map_iterator_fc4e::new(__hash_table_4873::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_cabf {
        __hash_map_iterator_cabf::new(__hash_table_9b45::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_2f3f {
        __hash_map_iterator_2f3f::new(__hash_table_d3be::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_Block_ptr_640b {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_bbd7 {
        __hash_map_const_iterator_bbd7::new(__hash_table_0cf7::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_cbdd {
        __hash_map_const_iterator_cbdd::new(__hash_table_1052::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_140f {
        __hash_map_const_iterator_140f::new(__hash_table_e7d5::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_Constant_58c4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___hash_map_const_iterator_e509_ae509 {
        __Cr___hash_map_const_iterator_e509_ae509::new(__hash_table_1b2b::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_b577 {
        __hash_map_const_iterator_b577::new(__hash_table_4086::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_0c72 {
        __hash_map_const_iterator_0c72::new(__hash_table_12b4::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_7373 {
        __hash_map_const_iterator_7373::new___hash_const_iterator_41b0(__hash_table_6b60::begin(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_1177 {
        __hash_map_const_iterator_1177::new___hash_const_iterator_d6d5(__hash_table_c4d3::begin(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_d5db {
        __hash_map_const_iterator_d5db::new(__hash_table_2945::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_3982 {
        __hash_map_const_iterator_3982::new(__hash_table_a850::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_6406 {
        __hash_map_const_iterator_6406::new(__hash_table_b4cd::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_6f0a {
        __hash_map_const_iterator_6f0a::new(__hash_table_acd9::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_88bd {
        __hash_map_const_iterator_88bd::new(__hash_table_2529::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_bbf4 {
        __hash_map_const_iterator_bbf4::new(__hash_table_6326::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___hash_map_const_iterator_e509_8e509 {
        __Cr___hash_map_const_iterator_e509_8e509::new(__hash_table_e1fc::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_4c48 {
        __hash_map_const_iterator_4c48::new(__hash_table_1199::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_6082 {
        __hash_map_const_iterator_6082::new(__hash_table_fd5f::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_3953 {
        __hash_map_const_iterator_3953::new(__hash_table_c6ac::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_60a2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_map_const_iterator_e01d {
        __hash_map_const_iterator_e01d::new(__hash_table_16e8::begin(&raw const (*this).__table_))
    }
}

impl unordered_map_const_Block_ptr_edf5 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_61f2 {
        __hash_map_const_iterator_61f2::new(__hash_table_1295::end(&raw const (*this).__table_))
    }
}

impl unordered_map_const_Block_ptr_640b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_bbd7 {
        __hash_map_const_iterator_bbd7::new(__hash_table_0cf7::end(&raw const (*this).__table_))
    }
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_ff9a {
        __hash_map_const_iterator_ff9a::new(__hash_table_f629::end(&raw const (*this).__table_))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_cbdd {
        __hash_map_const_iterator_cbdd::new(__hash_table_1052::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_d820 {
        __hash_map_const_iterator_d820::new___hash_const_iterator_2b57(__hash_table_89cd::end_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_c9fb {
        __hash_map_const_iterator_c9fb::new(__hash_table_bec4::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_38d2 {
        __hash_map_const_iterator_38d2::new(__hash_table_88c8::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_2a0f {
        __hash_map_const_iterator_2a0f::new(__hash_table_0ff6::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_140f {
        __hash_map_const_iterator_140f::new(__hash_table_e7d5::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_fb8c {
        __hash_map_const_iterator_fb8c::new(__hash_table_5fe5::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_Global_Value {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_a344 {
        __hash_map_const_iterator_a344::new(__hash_table_9597::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_Constant_58c4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___hash_map_const_iterator_e509_ae509 {
        __Cr___hash_map_const_iterator_e509_ae509::new(__hash_table_1b2b::end(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_9f4c {
        __hash_map_const_iterator_9f4c::new(__hash_table_efee::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_b577 {
        __hash_map_const_iterator_b577::new(__hash_table_4086::end(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_8523 {
        __hash_map_const_iterator_8523::new(__hash_table_6d31::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_61f5 {
        __hash_map_const_iterator_61f5::new(__hash_table_e274::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_1441 {
        __hash_map_const_iterator_1441::new(__hash_table_b057::end(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_b735 {
        __hash_map_const_iterator_b735::new___hash_const_iterator_cce5(__hash_table_911c::end_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_ffa0 {
        __hash_map_const_iterator_ffa0::new___hash_const_iterator_9a38(__hash_table_6f27::end_const(
            &raw const (*this).__table_,
        ))
    }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_e643 {
        __hash_map_const_iterator_e643::new(__hash_table_44bf::end(&raw const (*this).__table_))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_0c72 {
        __hash_map_const_iterator_0c72::new(__hash_table_12b4::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_7373 {
        __hash_map_const_iterator_7373::new___hash_const_iterator_41b0(__hash_table_6b60::end(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_1177 {
        __hash_map_const_iterator_1177::new___hash_const_iterator_d6d5(__hash_table_c4d3::end_const(
            &raw const (*this).__table_,
        ))
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_724f {
        __hash_map_const_iterator_724f::new(__hash_table_9120::end(&raw const (*this).__table_))
    }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_d5db {
        __hash_map_const_iterator_d5db::new(__hash_table_2945::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_3982 {
        __hash_map_const_iterator_3982::new(__hash_table_a850::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_6406 {
        __hash_map_const_iterator_6406::new(__hash_table_b4cd::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_6f0a {
        __hash_map_const_iterator_6f0a::new(__hash_table_acd9::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_88bd {
        __hash_map_const_iterator_88bd::new(__hash_table_2529::end(&raw const (*this).__table_))
    }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_bbf4 {
        __hash_map_const_iterator_bbf4::new(__hash_table_6326::end(&raw const (*this).__table_))
    }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_59bc {
        __hash_map_const_iterator_59bc::new(__hash_table_789d::end(&raw const (*this).__table_))
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __Cr___hash_map_const_iterator_e509_8e509 {
        __Cr___hash_map_const_iterator_e509_8e509::new(__hash_table_e1fc::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_4c48 {
        __hash_map_const_iterator_4c48::new(__hash_table_1199::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_6082 {
        __hash_map_const_iterator_6082::new(__hash_table_fd5f::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_2a3f {
        __hash_map_const_iterator_2a3f::new(__hash_table_3ef3::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_7423 {
        __hash_map_const_iterator_7423::new(__hash_table_240d::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_174e {
        __hash_map_const_iterator_174e::new(__hash_table_03b1::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_3953 {
        __hash_map_const_iterator_3953::new(__hash_table_c6ac::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_NativeModule_ptr_60a2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_e01d {
        __hash_map_const_iterator_e01d::new(__hash_table_16e8::end(&raw const (*this).__table_))
    }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_41ff {
        __hash_map_const_iterator_41ff::new(__hash_table_4568::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_void_ptr_SerializerReference {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_0f50 {
        __hash_map_const_iterator_0f50::new(__hash_table_7b12::end(&raw const (*this).__table_))
    }
}

impl unordered_map_const_Block_ptr_edf5 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_Block_ptr_IterationCount) -> pair_c8a1 {
        pair_c8a1::new_4884(__hash_table_1295::__emplace_unique_f449(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_const_Block_ptr_640b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_Block_ptr_LoopInfo) -> pair_0e2b {
        pair_0e2b::new_4844(__hash_table_0cf7::__emplace_unique_pair_const_Block_ptr_LoopInfo(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_void_ptr_c98d) -> pair_b4d4 {
        pair_b4d4::new_e750(__hash_table_95f8::__emplace_unique_345b(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_const_void_ptr_usize {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut __Cr_pair_const_void_ptr_usize_ee42e) -> pair_2c12 {
        pair_2c12::new_d756(__hash_table_d6d7::__emplace_unique_pair_const_void_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_i32_a4c7 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_i32_71f1) -> pair_694a {
        pair_694a::new_1b1b(__hash_table_7a35::__emplace_unique_3957(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_483c {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_i32_5d17) -> pair_ced9 {
        pair_ced9::new_79c3(__hash_table_1ed3::__emplace_unique_77ed(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_Variable_3ca3 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_i32_Variable) -> pair_aba8 {
        pair_aba8::new_81e2(__hash_table_ab3d::__emplace_unique_pair_const_i32_Variable(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_usize_const_u8_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_usize_const_u8_ptr) -> pair_f1e5 {
        pair_f1e5::new_221d(__hash_table_5b26::__emplace_unique_pair_const_usize_const_u8_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_usize_const_u16_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_usize_const_u16_ptr) -> pair_010b {
        pair_010b::new_e3d1(__hash_table_ac36::__emplace_unique_pair_const_usize_const_u16_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_Handle_Module_0548 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_0776) -> pair_c835 {
        pair_c835::new_8f3f(__hash_table_e190::__emplace_unique_6a23(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_0cf4) -> pair_4701 {
        pair_4701::new_bd77(__hash_table_070f::__emplace_unique_ae7c(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_9342 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_b12d) -> pair_d901 {
        pair_d901::new_2183(__hash_table_6326::__emplace_unique_903f(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_cfb2) -> pair_1db8 {
        pair_1db8::new_415a(__hash_table_789d::__emplace_unique_e79d(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_e2e3 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_454e) -> pair_90a3 {
        pair_90a3::new_9a4e(__hash_table_4784::__emplace_unique_3420(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_RpoNumber_8105 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_RpoNumber_2ac4) -> pair_159c {
        pair_159c::new_fcd7(__hash_table_5e05::__emplace_unique_78c3(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut __Cr_pair_const_OpIndex_BaseData_6c8c3) -> pair_6185 {
        pair_6185::new_e8f9(__hash_table_212d::__emplace_unique_pair_const_OpIndex_BaseData(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_58b8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_df50) -> pair_5c6c {
        pair_5c6c::new_ceab(__hash_table_c325::__emplace_unique_cc7e(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_70af) -> pair_f726 {
        pair_f726::new_0c59(__hash_table_3ef3::__emplace_unique_2247(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_5713) -> pair_7f51 {
        pair_7f51::new_9423(__hash_table_240d::__emplace_unique_8067(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut __Cr_pair_const_void_ptr_usize_3db30) -> pair_4d9e {
        pair_4d9e::new_8c6f(__hash_table_d3be::__emplace_unique_pair_const_void_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        p1: __hash_map_const_iterator_d106,
        __x: *mut pair_const_i32_534b,
    ) -> __hash_map_iterator_0ce7 {
        __hash_map_iterator_0ce7::new(__hash_table_749a::__emplace_unique_6539(&raw mut (*this).__table_, __x).first)
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn insert_dbca(this: *mut Self, __x: *mut pair_i32_7c1b) -> pair_a81a {
        pair_a81a::new_b5cb(__hash_table_0ff6::__emplace_unique_d689(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn insert_32ba(this: *mut Self, __x: *mut pair_i32_4fab) -> pair_66e0 {
        pair_66e0::new_a571(__hash_table_aa70::__emplace_unique_9035(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn insert_pair_i32_V8DebuggerId_0(this: *mut Self, __x: *mut pair_i32_V8DebuggerId) -> pair_2cea {
        pair_2cea::new_e76b(__hash_table_2ec4::__emplace_unique_pair_i32_V8DebuggerId(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn insert_pair_u32_State_0(this: *mut Self, __x: *mut pair_u32_State) -> pair_58a8 {
        pair_58a8::new_b0e5(__hash_table_911c::__emplace_unique_pair_u32_State(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn insert_pair_u32_VirtualObject_ptr_0(
        this: *mut Self,
        __x: *mut pair_u32_VirtualObject_ptr,
    ) -> __Cr_pair_3228_b3228 {
        __Cr_pair_3228_b3228::new_ce2c(__hash_table_6f27::__emplace_unique_pair_u32_VirtualObject_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_usize_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn insert_pair_usize_unique_ptr_i8_array_0(
        this: *mut Self,
        __x: *mut pair_usize_unique_ptr_i8_array,
    ) -> pair_3543 {
        pair_3543::new_0f55(__hash_table_660f::__emplace_unique_pair_usize_unique_ptr_i8_array(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn insert_cc10(this: *mut Self, __x: *mut pair_ThreadId_66c4) -> pair_b434 {
        pair_b434::new_46ca(__hash_table_cb22::__emplace_unique_bcff(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_Handle_String__9318 {
    #[inline]
    pub unsafe fn insert_5e2d(this: *mut Self, __x: *mut pair_Handle_String__Handle_Cell) -> pair_3c89 {
        pair_3c89::new_16a3(__hash_table_c9aa::__emplace_unique_pair_Handle_String__Handle_Cell(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn insert_8e18(this: *mut Self, __x: *mut pair_Tagged_Map_JSObjectFieldStats) -> pair_4e26 {
        pair_4e26::new_4b62(__hash_table_bda6::__emplace_unique_62b5(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn insert_fbb3(this: *mut Self, __x: *mut pair_NativeModule_ptr_039e) -> pair_8dfa {
        pair_8dfa::new_02e9(__hash_table_c6ac::__emplace_unique_b30a(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn insert_pair_i32_V8DebuggerId_0___hash_map_const_iterator_5a17(
        this: *mut Self,
        p1: __hash_map_const_iterator_5a17,
        __x: *mut pair_i32_V8DebuggerId,
    ) -> __hash_map_iterator_3996 {
        Self::insert_pair_i32_V8DebuggerId_0(this, __x).first
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn insert_pair_u32_State_0___hash_map_const_iterator_b735(
        this: *mut Self,
        p1: __hash_map_const_iterator_b735,
        __x: *mut pair_u32_State,
    ) -> __hash_map_iterator_01be {
        Self::insert_pair_u32_State_0(this, __x).first
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn insert_pair_u32_VirtualObject_ptr_0___hash_map_const_iterator_ffa0(
        this: *mut Self,
        p1: __hash_map_const_iterator_ffa0,
        __x: *mut pair_u32_VirtualObject_ptr,
    ) -> __hash_map_iterator_3019 {
        Self::insert_pair_u32_VirtualObject_ptr_0(this, __x).first
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn emplace_WasmCode_ptr_ref_0c65(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr_DebugSideTable,
    ) -> pair_46cf {
        pair_46cf::new_445d(__hash_table_1052::__emplace_unique_WasmCode_ptr_ref_6eca(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_dce0 {
    #[inline]
    pub unsafe fn emplace_WasmCode_ptr_ref_UniqueArray_u8(
        this: *mut Self,
        __args: *mut *const WasmCode,
        __args_2: *mut UniqueArray_u8,
    ) -> pair_eabb {
        pair_eabb::new_62c2(__hash_table_2a24::__emplace_unique_WasmCode_ptr_ref_UniqueArray_u8(
            &raw mut (*this).__table_,
            __args,
            __args_2,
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
        pair_42ca::new_9228(__hash_table_f48a::__emplace_unique_void_ptr_ref_void_ptr_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_6e0e {
    #[inline]
    pub unsafe fn emplace_e131(
        this: *mut Self,
        __args: *mut *mut PageMemoryRegion,
        __args_2: *mut unique_ptr_PageMemoryRegion,
    ) -> pair_a167 {
        pair_a167::new_e884(__hash_table_4ac0::__emplace_unique_0bbe(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn emplace_i32_ref_set_Builtin(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut set_Builtin,
    ) -> pair_0a11 {
        pair_0a11::new_aef9(__hash_table_bec4::__emplace_unique_i32_ref_set_Builtin(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn emplace_i32_ref_c3aa(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr_WasmWrapperHandle,
    ) -> pair_56cd {
        pair_56cd::new_ad79(__hash_table_88c8::__emplace_unique_i32_ref_6937(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn emplace_i32_ref_ProfileStackTrace(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut ProfileStackTrace,
    ) -> pair_5f31 {
        pair_5f31::new_179e(__hash_table_11ef::__emplace_unique_i32_ref_ProfileStackTrace(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_vector_Sampler_ptr {
    #[inline]
    pub unsafe fn emplace_i32_ref_vector_Sampler_ptr(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut vector_Sampler_ptr,
    ) -> pair_a286 {
        pair_a286::new_b087(__hash_table_aa25::__emplace_unique_i32_ref_vector_Sampler_ptr(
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
        __args_2: *mut shared_ptr_AsyncStackTrace,
    ) -> pair_4263 {
        pair_4263::new_195e(__hash_table_5fe5::__emplace_unique_i32_ref_7b86(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_usize {
    #[inline]
    pub unsafe fn emplace_i32_ref_usize(this: *mut Self, __args: *mut i32, __args_2: *mut usize) -> pair_214f {
        pair_214f::new_4d2c(__hash_table_b105::__emplace_unique_i32_ref_usize(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_i32_SmallVector_i32_32 {
    #[inline]
    pub unsafe fn emplace_i32_ref_SmallVector_i32_32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut SmallVector_i32_32,
    ) -> pair_2f1f {
        pair_2f1f::new_9691(__hash_table_ff4b::__emplace_unique_i32_ref_SmallVector_i32_32(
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
        pair_5493::new_3ba3(__hash_table_1b2b::__emplace_unique_i32_ref_Constant_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_string_Builtin {
    #[inline]
    pub unsafe fn emplace_string_ref_Builtin_ref(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Builtin,
    ) -> pair_a2ea {
        pair_a2ea::new_5ee5(__hash_table_c338::__emplace_unique_string_ref_Builtin_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_vector_u32 {
    #[inline]
    pub unsafe fn emplace_i32_ref_vector_u32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector_u32,
    ) -> pair_cd0e {
        pair_cd0e::new_90ce(__hash_table_1832::__emplace_unique_i32_ref_vector_u32(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn emplace_pair_u32_u32(this: *mut Self, __args: *mut pair_u32_u32) -> pair_4a63 {
        pair_4a63::new_0f65(__hash_table_6d31::__emplace_unique_pair_u32_u32(&raw mut (*this).__table_, __args))
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_u32_ref(this: *mut Self, __args: *mut u32, __args_2: *mut u32) -> pair_4a63 {
        pair_4a63::new_0f65(__hash_table_6d31::__emplace_unique_u32_ref_u32_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn emplace_i32_usize_ptr_ref(this: *mut Self, __args: *mut i32, __args_2: *mut *mut usize) -> pair_d998 {
        pair_d998::new_d650(__hash_table_e274::__emplace_unique_i32_usize_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn emplace_u32_ref_BranchHint_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut BranchHint,
    ) -> pair_4cb6 {
        pair_4cb6::new_82e0(__hash_table_b057::__emplace_unique_u32_ref_BranchHint_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn emplace_u32_ref_BranchHintMap(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut BranchHintMap,
    ) -> pair_9e1e {
        pair_9e1e::new_aab5(__hash_table_44bf::__emplace_unique_u32_ref_BranchHintMap(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn emplace_u32_ref_FunctionTypeFeedback(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut FunctionTypeFeedback,
    ) -> pair_54ef {
        pair_54ef::new_166a(__hash_table_12b4::__emplace_unique_u32_ref_FunctionTypeFeedback(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_u32 {
    #[inline]
    pub unsafe fn emplace_usize_u32_ref(this: *mut Self, __args: *mut usize, __args_2: *mut u32) -> pair_f592 {
        pair_f592::new_d3c7(__hash_table_0b07::__emplace_unique_usize_u32_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn emplace_usize_ref_u32(this: *mut Self, __args: *mut usize, __args_2: *mut u32) -> pair_f592 {
        pair_f592::new_d3c7(__hash_table_6b60::__emplace_unique_usize_ref_u32(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn emplace_836f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_25bb7,
        __args_3: *mut tuple_Isolate_ptr_ref_f986,
    ) -> pair_a696 {
        pair_a696::new_d9e6(__hash_table_707d::__emplace_unique_43e9(
            &raw mut (*this).__table_,
            __args,
            __args_2,
            __args_3,
        ))
    }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn emplace_usize_ref_void_ptr_ref(
        this: *mut Self,
        __args: *const usize,
        __args_2: *const *mut rt::c_void,
    ) -> pair_7718 {
        pair_7718::new_fc18(__hash_table_e94e::__emplace_unique_usize_ref_void_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn emplace_BasePage_ptr_ref_52cd(
        this: *mut Self,
        __args: *mut *mut BasePage,
        __args_2: *mut unique_ptr_4834,
    ) -> pair_e776 {
        pair_e776::new_000f(__hash_table_94d4::__emplace_unique_BasePage_ptr_ref_8fee(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Builtin_f708 {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_19ac(
        this: *mut Self,
        __args: *mut Builtin,
        __args_2: *mut unordered_map_i32_set_Builtin,
    ) -> pair_ef73 {
        pair_ef73::new_e031(__hash_table_4976::__emplace_unique_Builtin_ref_0501(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_CallProbabilities(
        this: *mut Self,
        __args: *mut Builtin,
        __args_2: *mut CallProbabilities,
    ) -> pair_753a {
        pair_753a::new_8630(__hash_table_1e0f::__emplace_unique_Builtin_ref_CallProbabilities(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_i32_ref(this: *mut Self, __args: *mut Builtin, __args_2: *mut i32) -> pair_3d0e {
        pair_3d0e::new_9a0e(__hash_table_1242::__emplace_unique_Builtin_ref_i32_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_CallProbability_ref(
        this: *mut Self,
        __args: *const Builtin,
        __args_2: *mut CallProbability,
    ) -> pair_52da {
        pair_52da::new_c2f4(__hash_table_9120::__emplace_unique_Builtin_ref_CallProbability_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Builtin_Cluster_ptr {
    #[inline]
    pub unsafe fn emplace_Builtin_ref_Cluster_ptr(
        this: *mut Self,
        __args: *mut Builtin,
        __args_2: *mut *mut Cluster,
    ) -> pair_a0e8 {
        pair_a0e8::new_1157(__hash_table_03b9::__emplace_unique_Builtin_ref_Cluster_ptr(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_4635(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut unique_ptr_IsolateInfo,
    ) -> pair_e380 {
        pair_e380::new_3750(__hash_table_a850::__emplace_unique_Isolate_ptr_ref_71e6(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn emplace_Sample_ptr_unique_ptr_Sample(
        this: *mut Self,
        __args: *mut *mut SamplingHeapProfiler_Sample,
        __args_2: *mut unique_ptr_Sample,
    ) -> pair_c7e2 {
        pair_c7e2::new_e27a(__hash_table_acd9::__emplace_unique_Sample_ptr_unique_ptr_Sample(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_Scope_ptr_i32 {
    #[inline]
    pub unsafe fn emplace_Scope_ptr_ref_i32_ref(
        this: *mut Self,
        __args: *mut *mut Scope,
        __args_2: *mut i32,
    ) -> pair_e785 {
        pair_e785::new_80b0(__hash_table_45ab::__emplace_unique_Scope_ptr_ref_i32_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_FunctionSig_85d3 {
    #[inline]
    pub unsafe fn emplace_FunctionSig_ref_049e(
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> pair_da9b {
        pair_da9b::new_61aa(__hash_table_e5af::__emplace_unique_FunctionSig_ref_db0f(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn emplace_4364(
        this: *mut Self,
        __args: *mut Tagged_EphemeronHashTable,
        __args_2: *mut flat_hash_set_i32_Hash_i32_e113,
    ) -> pair_4701 {
        pair_4701::new_bd77(__hash_table_070f::__emplace_unique_6ca3(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn emplace_Tagged_HeapObject_i8_ptr_ref(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut *const i8,
    ) -> pair_404f {
        pair_404f::new_30d2(__hash_table_2a2a::__emplace_unique_Tagged_HeapObject_i8_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn emplace_cfc5(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut Tagged_HeapObject,
    ) -> pair_3344 {
        pair_3344::new_ab26(__hash_table_2529::__emplace_unique_930c(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn emplace_627d(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut V8HeapExplorer_NativeContextTagInfo,
    ) -> pair_8c02 {
        pair_8c02::new_7909(__hash_table_485b::__emplace_unique_b303(&raw mut (*this).__table_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_4f47(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut V8HeapExplorer_NativeContextTagInfo,
    ) -> pair_8c02 {
        pair_8c02::new_7909(__hash_table_485b::__emplace_unique_ac4c(&raw mut (*this).__table_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_9fa3(
        this: *mut Self,
        __args: *mut Tagged_JSPrototype,
        __args_2: *mut V8HeapExplorer_NativeContextTagInfo,
    ) -> pair_8c02 {
        pair_8c02::new_7909(__hash_table_485b::__emplace_unique_3fa5(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_ZoneVector_Node_ptr(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut internal_ZoneVector_Node_ptr_45226,
    ) -> pair_23c3 {
        pair_23c3::new_50a4(__hash_table_e1fc::__emplace_unique_Node_ptr_ref_ZoneVector_Node_ptr(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn emplace_OpIndex_ref_a7b7(
        this: *mut Self,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector_PackNode_ptr,
    ) -> pair_985d {
        pair_985d::new_93f3(__hash_table_1199::__emplace_unique_OpIndex_ref_d04f(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_OpIndex_ref_f511(
        this: *mut Self,
        __args: *mut OpIndex,
        __args_2: *mut ZoneVector_PackNode_ptr,
    ) -> pair_985d {
        pair_985d::new_93f3(__hash_table_1199::__emplace_unique_OpIndex_ref_3fde(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_OpIndex_88f0 {
    #[inline]
    pub unsafe fn emplace_OpIndex_ref_d80b(
        this: *mut Self,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector_ShufflePackNode_ptr,
    ) -> pair_8165 {
        pair_8165::new_978b(__hash_table_8204::__emplace_unique_OpIndex_ref_f78b(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_OpIndex_ref_5886(
        this: *mut Self,
        __args: *mut OpIndex,
        __args_2: *mut ZoneVector_ShufflePackNode_ptr,
    ) -> pair_8165 {
        pair_8165::new_978b(__hash_table_8204::__emplace_unique_OpIndex_ref_3612(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn emplace_2067(
        this: *mut Self,
        __args: *mut V8Debugger_CachedStackFrameKey,
        __args_2: *mut shared_ptr_StackFrame,
    ) -> pair_ea53 {
        pair_ea53::new_6a30(__hash_table_1af9::__emplace_unique_129b(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_map_void_ptr_SerializerReference {
    #[inline]
    pub unsafe fn emplace_void_ptr_ref_f067(
        this: *mut Self,
        __args: *mut *mut rt::c_void,
        __args_2: *mut SerializerReference,
    ) -> pair_2390 {
        pair_2390::new_f4eb(__hash_table_7b12::__emplace_unique_void_ptr_ref_daea(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn try_emplace_u32(this: *mut Self, __k: *const JSDispatchHandle, __args: *mut u32) -> pair_4b6f {
        pair_4b6f::new_f4b9(__hash_table_87dd::__emplace_unique_29a6(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_JSDispatchHandle_ref(__k),
            &mut forward_as_tuple_u32(__args),
        ))
    }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn try_emplace_ca54(
        this: *mut Self,
        __k: *mut i32,
        __args: *mut Tagged_Script,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut AllocationTracker,
        __args_5: *const DisallowGarbageCollection,
    ) -> pair_d0f6 {
        pair_d0f6::new_364a(__hash_table_b5ba::__emplace_unique_a408(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple_15f0(__args, __args_3, __args_4, __args_5),
        ))
    }
}

impl unordered_map_8680 {
    #[inline]
    pub unsafe fn insert_or_assign_Block_ptr(
        this: *mut Self,
        __k: *const *const BasicBlock,
        __v: *mut *mut Block,
    ) -> pair_7e8a {
        let res = pair_7e8a::new_18d3(__hash_table_35a9::__emplace_unique_BasicBlock_ptr_ref_Block_ptr(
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

impl unordered_map_fc36 {
    #[inline]
    pub unsafe fn insert_or_assign_V_Any_ref(
        this: *mut Self,
        __k: *const *const NodeBase,
        __v: *mut V_Any,
    ) -> pair_2018 {
        let res = pair_2018::new_0f0a(__hash_table_cd96::__emplace_unique_NodeBase_ptr_ref_V_Any_ref(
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
        let res =
            pair_5d90::new_fb91(__hash_table_b91f::__emplace_unique_u32_ref_a4a6(&raw mut (*this).__table_, __k, __v));
        if !res.second {
            (*res.first.op_arrow()).second = *__v;
        }
        res
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_c8ec) -> __hash_map_iterator_c8ec {
        __hash_map_iterator_c8ec::new(__hash_table_95f8::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_ca43::new(__p.__i_),
        ))
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn erase___hash_map_iterator_e6ec(
        this: *mut Self,
        __p: __hash_map_iterator_e6ec,
    ) -> __hash_map_iterator_e6ec {
        __hash_map_iterator_e6ec::new(__hash_table_0ff6::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_2fc8::new(__p.__i_),
        ))
    }
}

impl unordered_map_i32_vector_Sampler_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_3260) -> __hash_map_iterator_3260 {
        __hash_map_iterator_3260::new(__hash_table_aa25::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_44d5::new(__p.__i_),
        ))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_b99c) -> __hash_map_iterator_b99c {
        __hash_map_iterator_b99c::new(__hash_table_5fe5::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_5a8d::new(__p.__i_),
        ))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_3137) -> __hash_map_iterator_3137 {
        __hash_map_iterator_3137::new(__hash_table_e274::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_63c3::new(__p.__i_),
        ))
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_4519) -> __hash_map_iterator_4519 {
        __hash_map_iterator_4519::new(__hash_table_00f3::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_c594::new(__p.__i_),
        ))
    }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn erase___hash_map_iterator_d621(
        this: *mut Self,
        __p: __hash_map_iterator_d621,
    ) -> __hash_map_iterator_d621 {
        __hash_map_iterator_d621::new(__hash_table_7d97::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_517d::new(__p.__i_),
        ))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_3f67) -> __hash_map_iterator_3f67 {
        __hash_map_iterator_3f67::new(__hash_table_a850::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_9105::new(__p.__i_),
        ))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_9e4c) -> __hash_map_iterator_9e4c {
        __hash_map_iterator_9e4c::new(__hash_table_b4cd::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_7ff2::new(__p.__i_),
        ))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_3c02) -> __hash_map_iterator_3c02 {
        __hash_map_iterator_3c02::new(__hash_table_070f::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_81c4::new(__p.__i_),
        ))
    }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_c569) -> __hash_map_iterator_c569 {
        __hash_map_iterator_c569::new(__hash_table_5f4a::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_dd4b::new(__p.__i_),
        ))
    }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_0d47) -> __hash_map_iterator_0d47 {
        __hash_map_iterator_0d47::new(__hash_table_0bbf::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_0b9f::new(__p.__i_),
        ))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_356f) -> __hash_map_iterator_356f {
        __hash_map_iterator_356f::new(__hash_table_c6ac::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_6e96::new(__p.__i_),
        ))
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn erase___hash_map_iterator_61cd(
        this: *mut Self,
        __p: __hash_map_iterator_61cd,
    ) -> __hash_map_iterator_61cd {
        __hash_map_iterator_61cd::new(__hash_table_1e69::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_54ae::new(__p.__i_),
        ))
    }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_ec4b) -> __hash_map_iterator_ec4b {
        __hash_map_iterator_ec4b::new(__hash_table_0adc::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_1445::new(__p.__i_),
        ))
    }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_1028) -> __hash_map_iterator_1028 {
        __hash_map_iterator_1028::new(__hash_table_011e::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_7247::new(__p.__i_),
        ))
    }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn erase___hash_map_iterator_8b84(
        this: *mut Self,
        __p: __hash_map_iterator_8b84,
    ) -> __hash_map_iterator_8b84 {
        __hash_map_iterator_8b84::new(__hash_table_9ebc::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_722d::new(__p.__i_),
        ))
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_864f) -> __hash_map_iterator_864f {
        __hash_map_iterator_864f::new(__hash_table_1af9::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_befc::new(__p.__i_),
        ))
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn erase___hash_map_iterator_cabf(
        this: *mut Self,
        __p: __hash_map_iterator_cabf,
    ) -> __hash_map_iterator_cabf {
        __hash_map_iterator_cabf::new(__hash_table_9b45::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_0422::new(__p.__i_),
        ))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const WasmCode) -> usize {
        __hash_table_1052::__erase_unique_const_WasmCode_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_6e0e {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut PageMemoryRegion) -> usize {
        __hash_table_4ac0::__erase_unique_PageMemoryRegion_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_89cd::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_9b5e::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_88c8::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_d806::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_9c3e::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_0ff6::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_aa70::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_749a::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_Global_Value {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_9597::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_b5ba::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_efee::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_string_vector_Flag_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const string) -> usize {
        __hash_table_101e::__erase_unique_string(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __hash_table_707d::__erase_unique_usize(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __hash_table_7d97::__erase_unique_usize(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const ThreadId) -> usize {
        __hash_table_cb22::__erase_unique_ThreadId(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_Isolate_ptr_a0ef {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Isolate) -> usize {
        __hash_table_497d::__erase_unique_Isolate_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_Sample_ptr_unique_ptr_Sample {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut SamplingHeapProfiler_Sample) -> usize {
        __hash_table_acd9::__erase_unique_Sample_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut NativeModule) -> usize {
        __hash_table_1e69::__erase_unique_NativeModule_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const String16) -> usize {
        __hash_table_64e0::__erase_unique_String16(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const String16) -> usize {
        __hash_table_4568::__erase_unique_String16(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const String16) -> usize {
        __hash_table_377b::__erase_unique_String16(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const String16) -> usize {
        __hash_table_9ebc::__erase_unique_String16(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const String16) -> usize {
        __hash_table_3f4f::__erase_unique_String16(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut V8DebuggerAgentImpl) -> usize {
        __hash_table_fffa::__erase_unique_V8DebuggerAgentImpl_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut V8RuntimeAgentImpl) -> usize {
        __hash_table_4873::__erase_unique_V8RuntimeAgentImpl_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut rt::c_void) -> usize {
        __hash_table_9b45::__erase_unique_void_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut rt::c_void) -> usize {
        __hash_table_d3be::__erase_unique_void_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_i32_a718 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_ee0a::clear(&raw mut (*this).__table_); }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_efee::clear(&raw mut (*this).__table_); }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_a41f::clear(&raw mut (*this).__table_); }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_6b60::clear(&raw mut (*this).__table_); }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_c4d3::clear(&raw mut (*this).__table_); }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_707d::clear(&raw mut (*this).__table_); }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_cb22::clear(&raw mut (*this).__table_); }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_43eb::clear(&raw mut (*this).__table_); }
}

impl unordered_map_MutablePage_ptr_55cf {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_2024::clear(&raw mut (*this).__table_); }
}

impl unordered_map_MutablePage_ptr_d661 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_6725::clear(&raw mut (*this).__table_); }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_070f::clear(&raw mut (*this).__table_); }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_789d::clear(&raw mut (*this).__table_); }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_8b75::clear(&raw mut (*this).__table_); }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_64e0::clear(&raw mut (*this).__table_); }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_011e::clear(&raw mut (*this).__table_); }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_9ebc::clear(&raw mut (*this).__table_); }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_3f4f::clear(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_9b45::clear(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_d3be::clear(&raw mut (*this).__table_); }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn merge_hash_OpIndex_equal_to_OpIndex(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).op_eq(Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __hash_table_fd5f::__node_handle_merge_unique_5aa3(&raw mut (*this).__table_, &raw mut (*__source).__table_);
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        __hash_table_8b75::swap(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const LoadOp) -> __hash_map_iterator_3ef5 {
        __hash_map_iterator_3ef5::new(__hash_table_bdc2::find_const_LoadOp_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_ab8d {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const Simd128ReplaceLaneOp) -> __hash_map_iterator_4f70 {
        __hash_map_iterator_4f70::new(__hash_table_5701::find_const_Simd128ReplaceLaneOp_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_3226 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const BasicBlock) -> __hash_map_iterator_40ce {
        __hash_map_iterator_40ce::new(__hash_table_5c9d::find_const_BasicBlock_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_8680 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const BasicBlock) -> __hash_map_iterator_fa90 {
        __hash_map_iterator_fa90::new(__hash_table_35a9::find_const_BasicBlock_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const DeoptFrame) -> __hash_map_iterator_b521 {
        __hash_map_iterator_b521::new(__hash_table_bb43::find_const_DeoptFrame_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_b376 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const NodeBase) -> __hash_map_iterator_a4a9 {
        __hash_map_iterator_a4a9::new(__hash_table_d164::find_const_NodeBase_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const VirtualObject) -> __hash_map_iterator_e681 {
        __hash_map_iterator_e681::new(__hash_table_4b63::find_const_VirtualObject_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const WasmCode) -> __hash_map_iterator_f650 {
        __hash_map_iterator_f650::new(__hash_table_1052::find_const_WasmCode_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_dce0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const WasmCode) -> __hash_map_iterator_c68b {
        __hash_map_iterator_c68b::new(__hash_table_2a24::find_const_WasmCode_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const rt::c_void) -> __hash_map_iterator_19fa {
        __hash_map_iterator_19fa::new(__hash_table_f48a::find_const_void_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_void_ptr_605c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const rt::c_void) -> __hash_map_iterator_c8ec {
        __hash_map_iterator_c8ec::new(__hash_table_95f8::find_const_void_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_8315 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_2c2b {
        __hash_map_iterator_2c2b::new(__hash_table_9b5e::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_045e {
        __hash_map_iterator_045e::new(__hash_table_bec4::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_41e0 {
        __hash_map_iterator_41e0::new(__hash_table_d806::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_3ee7 {
        __hash_map_iterator_3ee7::new(__hash_table_9c3e::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_e6ec {
        __hash_map_iterator_e6ec::new(__hash_table_0ff6::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_8649 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_652a {
        __hash_map_iterator_652a::new(__hash_table_aa70::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_vector_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_bc4e {
        __hash_map_iterator_bc4e::new(__hash_table_e7d5::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_ProfileStackTrace {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_1cae {
        __hash_map_iterator_1cae::new(__hash_table_11ef::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_vector_Sampler_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_3260 {
        __hash_map_iterator_3260::new(__hash_table_aa25::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_0ce7 {
        __hash_map_iterator_0ce7::new(__hash_table_749a::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_bed7 {
        __hash_map_iterator_bed7::new(__hash_table_b105::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_a4c7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_65f4 {
        __hash_map_iterator_65f4::new(__hash_table_7a35::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_ScriptData {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_f1dd {
        __hash_map_iterator_f1dd::new(__hash_table_b5ba::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_Handle_Object {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_78b7 {
        __hash_map_iterator_78b7::new(__hash_table_c7da::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_ba50 {
        __hash_map_iterator_ba50::new(__hash_table_252c::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_3599 {
        __hash_map_iterator_3599::new(__hash_table_f5f8::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_a718 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_0792 {
        __hash_map_iterator_0792::new(__hash_table_ee0a::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_483c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_2069 {
        __hash_map_iterator_2069::new(__hash_table_1ed3::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_Variable_3ca3 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_da83 {
        __hash_map_iterator_da83::new(__hash_table_ab3d::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_a046 {
        __hash_map_iterator_a046::new(__hash_table_efee::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_i32_V8DebuggerId {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_3996 {
        __hash_map_iterator_3996::new(__hash_table_2ec4::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_2f15 {
        __hash_map_iterator_2f15::new___hash_iterator_d41a(__hash_table_1c7b::find_string(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_c5d1 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const tuple_ValueNode_ptr_i32) -> __hash_map_iterator_d003 {
        __hash_map_iterator_d003::new(__hash_table_a41f::find_tuple_ValueNode_ptr_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_95a2 {
        __hash_map_iterator_95a2::new(__hash_table_6d31::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_3137 {
        __hash_map_iterator_3137::new(__hash_table_e274::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_cdc7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_02f6 {
        __hash_map_iterator_02f6::new(__hash_table_b91f::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_01be {
        __hash_map_iterator_01be::new(__hash_table_911c::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_3019 {
        __hash_map_iterator_3019::new(__hash_table_6f27::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __hash_map_iterator_9441 {
        __hash_map_iterator_9441::new(__hash_table_12b4::find_u32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_const_u8_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_59a8 {
        __hash_map_iterator_59a8::new(__hash_table_5b26::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_const_u16_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_85c1 {
        __hash_map_iterator_85c1::new(__hash_table_ac36::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_unique_ptr_i8_array {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_6a78 {
        __hash_map_iterator_6a78::new(__hash_table_660f::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_vector_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_b199 {
        __hash_map_iterator_b199::new(__hash_table_1382::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_4519 {
        __hash_map_iterator_4519::new(__hash_table_00f3::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_u32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_9483 {
        __hash_map_iterator_9483::new(__hash_table_0b07::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_Global_Context {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_91d1 {
        __hash_map_iterator_91d1::new(__hash_table_707d::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_Cancelable_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_d621 {
        __hash_map_iterator_d621::new(__hash_table_7d97::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_void_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_d206 {
        __hash_map_iterator_d206::new(__hash_table_e94e::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_JSDispatchHandle_u32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const JSDispatchHandle) -> __hash_map_iterator_92f7 {
        __hash_map_iterator_92f7::new(__hash_table_87dd::find_JSDispatchHandle(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_ThreadId_76b7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const ThreadId) -> __hash_map_iterator_40d1 {
        __hash_map_iterator_40d1::new(__hash_table_cb22::find_ThreadId(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_BasePage_ptr_3855 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut BasePage) -> __hash_map_iterator_4ede {
        __hash_map_iterator_4ede::new(__hash_table_94d4::find_BasePage_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Builtin_f708 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Builtin) -> __hash_map_iterator_7f9e {
        __hash_map_iterator_7f9e::new(__hash_table_4976::find_Builtin(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Builtin) -> __hash_map_iterator_49b6 {
        __hash_map_iterator_49b6::new(__hash_table_1e0f::find_Builtin(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Builtin) -> __hash_map_iterator_56fe {
        __hash_map_iterator_56fe::new(__hash_table_1242::find_Builtin(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_9ed4 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const CodeEntryAndPosition) -> __hash_map_iterator_a8ad {
        __hash_map_iterator_a8ad::new(__hash_table_2945::find_CodeEntryAndPosition(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_0420 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Handle_HeapObject) -> __hash_map_iterator_be2e {
        __hash_map_iterator_be2e::new(__hash_table_203c::find_Handle_HeapObject(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_InstanceType_fa78 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstanceType) -> __hash_map_iterator_b739 {
        __hash_map_iterator_b739::new(__hash_table_ef08::find_InstanceType(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Isolate) -> __hash_map_iterator_3f67 {
        __hash_map_iterator_3f67::new(__hash_table_a850::find_Isolate_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Isolate) -> __hash_map_iterator_9e4c {
        __hash_map_iterator_9e4c::new(__hash_table_b4cd::find_Isolate_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Scope_ptr_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Scope) -> __hash_map_iterator_497e {
        __hash_map_iterator_497e::new(__hash_table_45ab::find_Scope_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_FunctionSig_85d3 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const FunctionSig) -> __hash_map_iterator_b3cb {
        __hash_map_iterator_b3cb::new(__hash_table_e5af::find_FunctionSig(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_5a3f {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_EphemeronHashTable) -> __hash_map_iterator_3c02 {
        __hash_map_iterator_3c02::new(__hash_table_070f::find_Tagged_EphemeronHashTable(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_bb03 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_HeapObject) -> __hash_map_iterator_2b09 {
        __hash_map_iterator_2b09::new(__hash_table_2a2a::find_Tagged_HeapObject(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_HeapObject) -> __hash_map_iterator_f710 {
        __hash_map_iterator_f710::new(__hash_table_485b::find_Tagged_HeapObject(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Tagged_Map_b899 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_Map) -> __hash_map_iterator_29ba {
        __hash_map_iterator_29ba::new(__hash_table_bda6::find_Tagged_Map(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Node_ptr_bool_2f43 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __hash_map_iterator_6e72 {
        __hash_map_iterator_6e72::new(__hash_table_6669::find_Node_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Node_ptr_i32_78a0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __hash_map_iterator_d7dc {
        __hash_map_iterator_d7dc::new(__hash_table_327a::find_Node_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Node_ptr_6cb6 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __hash_map_iterator_2f5d {
        __hash_map_iterator_2f5d::new(__hash_table_e1fc::find_Node_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_e2e3 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const PropertyAccessTarget) -> __hash_map_iterator_c1a6 {
        __hash_map_iterator_c1a6::new(__hash_table_4784::find_PropertyAccessTarget(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_RpoNumber_8105 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RpoNumber) -> __hash_map_iterator_b12c {
        __hash_map_iterator_b12c::new(__hash_table_5e05::find_RpoNumber(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_OpIndex_a721 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const OpIndex) -> __hash_map_iterator_3a7d {
        __hash_map_iterator_3a7d::new(__hash_table_1199::find_OpIndex(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_OpIndex_88f0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const OpIndex) -> __hash_map_iterator_f53e {
        __hash_map_iterator_f53e::new(__hash_table_8204::find_OpIndex(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_OpIndex_17ef {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const OpIndex) -> __hash_map_iterator_52a1 {
        __hash_map_iterator_52a1::new(__hash_table_fd5f::find_OpIndex(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const OpIndex) -> __hash_map_iterator_213d {
        __hash_map_iterator_213d::new(__hash_table_212d::find_OpIndex(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_58b8 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const WasmMemoryAddress) -> __hash_map_iterator_9ceb {
        __hash_map_iterator_9ceb::new(__hash_table_c325::find_WasmMemoryAddress(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut InlinedAllocation) -> __hash_map_iterator_78e1 {
        __hash_map_iterator_78e1::new(__hash_table_3ef3::find_InlinedAllocation_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut ValueNode) -> __hash_map_iterator_9cec {
        __hash_map_iterator_9cec::new(__hash_table_240d::find_ValueNode_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Bytecode) -> __hash_map_iterator_fcba {
        __hash_map_iterator_fcba::new(__hash_table_03b1::find_Bytecode(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_08be {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut AsyncCompileJob) -> __hash_map_iterator_c569 {
        __hash_map_iterator_c569::new(__hash_table_5f4a::find_AsyncCompileJob_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_a457 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const ImportWrapperCacheKey) -> __hash_map_iterator_0d47 {
        __hash_map_iterator_0d47::new(__hash_table_0bbf::find_ImportWrapperCacheKey(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut NativeModule) -> __hash_map_iterator_356f {
        __hash_map_iterator_356f::new(__hash_table_c6ac::find_NativeModule_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut NativeModule) -> __hash_map_iterator_61cd {
        __hash_map_iterator_61cd::new(__hash_table_1e69::find_NativeModule_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_8abc {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const StackEntryWrapperCacheKey) -> __hash_map_iterator_ec4b {
        __hash_map_iterator_ec4b::new(__hash_table_0adc::find_StackEntryWrapperCacheKey(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_4913 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_b1e8 {
        __hash_map_iterator_b1e8::new(__hash_table_64e0::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_ce82 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_1028 {
        __hash_map_iterator_1028::new(__hash_table_011e::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_5637 {
        __hash_map_iterator_5637::new(__hash_table_4568::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_9450 {
        __hash_map_iterator_9450::new(__hash_table_377b::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_vector_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_8b84 {
        __hash_map_iterator_8b84::new(__hash_table_9ebc::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_e671 {
        __hash_map_iterator_e671::new(__hash_table_3f4f::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_String16_PropertyPreview_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_map_iterator_c825 {
        __hash_map_iterator_c825::new(__hash_table_36f8::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_b4ef {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const V8Debugger_CachedStackFrameKey) -> __hash_map_iterator_864f {
        __hash_map_iterator_864f::new(__hash_table_1af9::find_CachedStackFrameKey(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_void_ptr_c863 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut rt::c_void) -> __hash_map_iterator_cabf {
        __hash_map_iterator_cabf::new(__hash_table_9b45::find_void_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_void_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut rt::c_void) -> __hash_map_iterator_2f3f {
        __hash_map_iterator_2f3f::new(__hash_table_d3be::find_void_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_Block_ptr_edf5 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const Block) -> __hash_map_const_iterator_61f2 {
        __hash_map_const_iterator_61f2::new(__hash_table_1295::find_const_Block_ptr(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_const_Block_ptr_640b {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const Block) -> __hash_map_const_iterator_bbd7 {
        __hash_map_const_iterator_bbd7::new(__hash_table_0cf7::find_const_Block_ptr(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const BasicBlock) -> __hash_map_const_iterator_ff9a {
        __hash_map_const_iterator_ff9a::new(__hash_table_f629::find_const_BasicBlock_ptr(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_9650 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const *const WasmCode) -> __hash_map_const_iterator_cbdd {
        __hash_map_const_iterator_cbdd::new(__hash_table_1052::find_const_WasmCode_ptr_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_d820 {
        __hash_map_const_iterator_d820::new___hash_const_iterator_2b57(__hash_table_89cd::find_i32_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_c9fb {
        __hash_map_const_iterator_c9fb::new(__hash_table_bec4::find_i32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_38d2 {
        __hash_map_const_iterator_38d2::new(__hash_table_88c8::find_i32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_e97c {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_2a0f {
        __hash_map_const_iterator_2a0f::new(__hash_table_0ff6::find_i32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_fb8c {
        __hash_map_const_iterator_fb8c::new(__hash_table_5fe5::find_i32(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_Global_Value {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_a344 {
        __hash_map_const_iterator_a344::new(__hash_table_9597::find_i32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_Constant_58c4 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __Cr___hash_map_const_iterator_e509_ae509 {
        __Cr___hash_map_const_iterator_e509_ae509::new(__hash_table_1b2b::find_i32(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_String16 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __hash_map_const_iterator_9f4c {
        __hash_map_const_iterator_9f4c::new(__hash_table_efee::find_i32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_8523 {
        __hash_map_const_iterator_8523::new(__hash_table_6d31::find_u32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_u32_usize_ptr {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_61f5 {
        __hash_map_const_iterator_61f5::new(__hash_table_e274::find_u32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_1441 {
        __hash_map_const_iterator_1441::new(__hash_table_b057::find_u32(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_u32_State_c79a {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_b735 {
        __hash_map_const_iterator_b735::new___hash_const_iterator_cce5(__hash_table_911c::find_u32_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_u32_e1a2 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_ffa0 {
        __hash_map_const_iterator_ffa0::new___hash_const_iterator_9a38(__hash_table_6f27::find_u32_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl BranchHintInfo {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_e643 {
        __hash_map_const_iterator_e643::new(__hash_table_44bf::find_u32(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_0c72 {
        __hash_map_const_iterator_0c72::new(__hash_table_12b4::find_u32_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const usize) -> __hash_map_const_iterator_7373 {
        __hash_map_const_iterator_7373::new___hash_const_iterator_41b0(__hash_table_6b60::find_usize(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const usize) -> __hash_map_const_iterator_1177 {
        __hash_map_const_iterator_1177::new___hash_const_iterator_d6d5(__hash_table_c4d3::find_usize_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const Builtin) -> __hash_map_const_iterator_724f {
        __hash_map_const_iterator_724f::new(__hash_table_9120::find_Builtin(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const Tagged_HeapObject) -> __hash_map_const_iterator_88bd {
        __hash_map_const_iterator_88bd::new(__hash_table_2529::find_Tagged_HeapObject(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_FeedbackSource_0edb {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const FeedbackSource) -> __hash_map_const_iterator_59bc {
        __hash_map_const_iterator_59bc::new(__hash_table_789d::find_FeedbackSource(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_OpIndex_5fec {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const OpIndex) -> __hash_map_const_iterator_418a {
        __hash_map_const_iterator_418a::new(__hash_table_d854::find_OpIndex(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const *mut InlinedAllocation) -> __hash_map_const_iterator_2a3f {
        __hash_map_const_iterator_2a3f::new(__hash_table_3ef3::find_InlinedAllocation_ptr_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const *mut ValueNode) -> __hash_map_const_iterator_7423 {
        __hash_map_const_iterator_7423::new(__hash_table_240d::find_ValueNode_ptr_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_Bytecode_ba85 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const Bytecode) -> __hash_map_const_iterator_174e {
        __hash_map_const_iterator_174e::new(__hash_table_03b1::find_Bytecode_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_String16_unique_ptr_Value {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const String16) -> __hash_map_const_iterator_41ff {
        __hash_map_const_iterator_41ff::new(__hash_table_4568::find_String16_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_void_ptr_SerializerReference {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut rt::c_void) -> __hash_map_const_iterator_0f50 {
        __hash_map_const_iterator_0f50::new(__hash_table_7b12::find_void_ptr(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_i32_set_Builtin {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __hash_table_bec4::__count_unique_i32(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_u32_5c9f {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u32) -> usize {
        __hash_table_1a49::__count_unique_u32(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const usize) -> usize {
        __hash_table_c4d3::__count_unique_usize(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_Builtin_f708 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_4976::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_Builtin_CallProbabilities {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_1e0f::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_Builtin_u32 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_1242::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_9120::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_b4e5 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_2529::__count_unique_Tagged_HeapObject(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_String16_unordered_set_i32 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const String16) -> usize {
        __hash_table_377b::__count_unique_String16(&raw const (*this).__table_, __k)
    }
}

impl unordered_map_53e1 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *const BasicBlock) -> bool {
        !op_eq___hash_map_const_iterator_ff9a_ref(Self::find(this, __k), Self::end(this))
    }
}

impl unordered_map_u32_u32 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const u32) -> bool {
        !op_eq___hash_map_const_iterator_8523_ref(Self::find_const(this, __k), Self::end_const(this))
    }
}

impl unordered_map_c887 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        !op_eq___hash_map_const_iterator_2a3f_ref(Self::find_const(this, __k), Self::end_const(this))
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut ValueNode) -> bool {
        !op_eq___hash_map_const_iterator_7423_ref(Self::find_const(this, __k), Self::end_const(this))
    }
}

impl unordered_map_usize_u32_ContextHash {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        __hash_table_6b60::__reserve_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_const_Block_ptr_edf5 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_Block_ptr,
        __eql: equal_to_const_Block_ptr,
        __a: ZoneAllocator_7d2d,
    ) {
        (*this).__table_ = __hash_table_1295::new(
            &__unordered_map_hasher_const_Block_ptr_4467::new(__hf),
            &__unordered_map_equal_const_Block_ptr_d77e::new(__eql),
            &{ __a },
        );
        __hash_table_1295::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_const_Block_ptr_640b {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_Block_ptr,
        __eql: equal_to_const_Block_ptr,
        __a: ZoneAllocator_pair_const_Block_ptr_LoopInfo,
    ) {
        (*this).__table_ = __hash_table_0cf7::new(
            &__unordered_map_hasher_const_Block_ptr_9a24::new(__hf),
            &__unordered_map_equal_const_Block_ptr_0ea2::new(__eql),
            &{ __a },
        );
        __hash_table_0cf7::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_LoadOp_ptr,
        __eql: equal_to_const_LoadOp_ptr,
        __a: ZoneAllocator_819b,
    ) {
        (*this).__table_ = __hash_table_bdc2::new(
            &__unordered_map_hasher_const_LoadOp_ptr_5ce4::new(__hf),
            &__unordered_map_equal_const_LoadOp_ptr_0977::new(__eql),
            &{ __a },
        );
        __hash_table_bdc2::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_ab8d {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_Simd128ReplaceLaneOp_ptr,
        __eql: equal_to_const_Simd128ReplaceLaneOp_ptr,
        __a: ZoneAllocator_8101,
    ) {
        (*this).__table_ = __hash_table_5701::new(
            &__unordered_map_hasher_6aa1::new(__hf),
            &__unordered_map_equal_986b::new(__eql),
            &{ __a },
        );
        __hash_table_5701::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_8680 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_BasicBlock_ptr,
        __eql: equal_to_const_BasicBlock_ptr,
        __a: ZoneAllocator_7777,
    ) {
        (*this).__table_ = __hash_table_35a9::new(
            &__unordered_map_hasher_8870::new(__hf),
            &__unordered_map_equal_c0c0::new(__eql),
            &{ __a },
        );
        __hash_table_35a9::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_fc36 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_const_NodeBase_ptr,
        __eql: equal_to_const_NodeBase_ptr,
        __a: ZoneAllocator_pair_const_NodeBase_ptr_OpIndex,
    ) {
        (*this).__table_ = __hash_table_cd96::new(
            &__unordered_map_hasher_fba8::new(__hf),
            &__unordered_map_equal_6aaf::new(__eql),
            &{ __a },
        );
        __hash_table_cd96::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_a4c7 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_42b5,
    ) {
        (*this).__table_ = __hash_table_7a35::new(
            &__unordered_map_hasher_i32_0654::new(__hf),
            &__unordered_map_equal_i32_4ffd::new(__eql),
            &{ __a },
        );
        __hash_table_7a35::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_Constant_58c4 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_pair_const_i32_Constant,
    ) {
        (*this).__table_ = __hash_table_1b2b::new(
            &__unordered_map_hasher_i32_ac80::new(__hf),
            &__unordered_map_equal_i32_24c4::new(__eql),
            &{ __a },
        );
        __hash_table_1b2b::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_a718 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_b000,
    ) {
        (*this).__table_ = __hash_table_ee0a::new(
            &__unordered_map_hasher_i32_2e91::new(__hf),
            &__unordered_map_equal_i32_5f5c::new(__eql),
            &{ __a },
        );
        __hash_table_ee0a::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_Node_ptr_6f58 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_pair_const_i32_Node_ptr,
    ) {
        (*this).__table_ = __hash_table_fd44::new(
            &__unordered_map_hasher_i32_39ed::new(__hf),
            &__unordered_map_equal_i32_195e::new(__eql),
            &{ __a },
        );
        __hash_table_fd44::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_483c {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_6171,
    ) {
        (*this).__table_ = __hash_table_1ed3::new(
            &__unordered_map_hasher_i32_5fbc::new(__hf),
            &__unordered_map_equal_i32_fd9f::new(__eql),
            &{ __a },
        );
        __hash_table_1ed3::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_i32_Variable_3ca3 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_i32,
        __eql: equal_to_i32,
        __a: ZoneAllocator_pair_const_i32_Variable,
    ) {
        (*this).__table_ = __hash_table_ab3d::new(
            &__unordered_map_hasher_i32_4116::new(__hf),
            &__unordered_map_equal_i32_e64a::new(__eql),
            &{ __a },
        );
        __hash_table_ab3d::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_isize_Node_ptr_dfcb {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_isize,
        __eql: equal_to_isize,
        __a: ZoneAllocator_pair_const_isize_Node_ptr,
    ) {
        (*this).__table_ = __hash_table_b6ed::new(
            &__unordered_map_hasher_isize_bd83::new(__hf),
            &__unordered_map_equal_isize_eb22::new(__eql),
            &{ __a },
        );
        __hash_table_b6ed::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_pair_i32_i8_0fc6 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_pair_i32_i8,
        __eql: equal_to_pair_i32_i8,
        __a: ZoneAllocator_pair_const_pair_i32_i8_Node_ptr,
    ) {
        (*this).__table_ = __hash_table_d300::new(
            &__unordered_map_hasher_pair_i32_i8_2d76::new(__hf),
            &__unordered_map_equal_pair_i32_i8_6c51::new(__eql),
            &{ __a },
        );
        __hash_table_d300::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_pair_isize_i8_38fc {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_pair_isize_i8,
        __eql: equal_to_pair_isize_i8,
        __a: ZoneAllocator_4e02,
    ) {
        (*this).__table_ = __hash_table_ee5b::new(
            &__unordered_map_hasher_pair_isize_i8_45d8::new(__hf),
            &__unordered_map_equal_pair_isize_i8_b10c::new(__eql),
            &{ __a },
        );
        __hash_table_ee5b::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_c5d1 {
    pub unsafe fn ctor_usize(
        this: *mut Self,
        __n: usize,
        __hf: hash_tuple_ValueNode_ptr_i32,
        __eql: equal_to_tuple_ValueNode_ptr_i32,
        __a: ZoneAllocator_5891,
    ) {
        (*this).__table_ = __hash_table_a41f::new(
            &__unordered_map_hasher_bce2::new(__hf),
            &__unordered_map_equal_00f9::new(__eql),
            &{ __a },
        );
        __hash_table_a41f::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_u32_i32_hash_u32_6d8c {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_u32,
        __eql: equal_to_u32,
        __a: ZoneAllocator_pair_const_u32_i32,
    ) {
        (*this).__table_ = __hash_table_93fc::new(
            &__unordered_map_hasher_u32_1db8::new(__hf),
            &__unordered_map_equal_u32_e979::new(__eql),
            &{ __a },
        );
        __hash_table_93fc::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_u32_cdc7 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_u32,
        __eql: equal_to_u32,
        __a: ZoneAllocator_d443,
    ) {
        (*this).__table_ = __hash_table_b91f::new(
            &__unordered_map_hasher_u32_e3c2::new(__hf),
            &__unordered_map_equal_u32_5d0e::new(__eql),
            &{ __a },
        );
        __hash_table_b91f::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_u32_5c9f {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_u32,
        __eql: equal_to_u32,
        __a: ZoneAllocator_a316,
    ) {
        (*this).__table_ = __hash_table_1a49::new(
            &__unordered_map_hasher_u32_3383::new(__hf),
            &__unordered_map_equal_u32_1243::new(__eql),
            &{ __a },
        );
        __hash_table_1a49::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_u32_State_c79a {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_u32,
        __eql: equal_to_u32,
        __a: ZoneAllocator_pair_const_u32_State,
    ) {
        (*this).__table_ = __hash_table_911c::new(
            &__unordered_map_hasher_u32_5b1f::new(__hf),
            &__unordered_map_equal_u32_eb88::new(__eql),
            &{ __a },
        );
        __hash_table_911c::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_u32_e1a2 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: crate::src::copies::base::hashing::hash_u32,
        __eql: equal_to_u32,
        __a: ZoneAllocator_pair_const_u32_VirtualObject_ptr,
    ) {
        (*this).__table_ = __hash_table_6f27::new(
            &__unordered_map_hasher_u32_19d2::new(__hf),
            &__unordered_map_equal_u32_e9e7::new(__eql),
            &{ __a },
        );
        __hash_table_6f27::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_Handle_Module_0548 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: ModuleHandleHash,
        __eql: ModuleHandleEqual,
        __a: ZoneAllocator_da50,
    ) {
        (*this).__table_ = __hash_table_e190::new(
            &__unordered_map_hasher_Handle_Module_341d::new(__hf),
            &__unordered_map_equal_Handle_Module_edde::new(__eql),
            &{ __a },
        );
        __hash_table_e190::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_Handle_String__9318 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: StringHandleHash,
        __eql: StringHandleEqual,
        __a: ZoneAllocator_3298,
    ) {
        (*this).__table_ = __hash_table_c9aa::new(
            &__unordered_map_hasher_Handle_String__a265::new(__hf),
            &__unordered_map_equal_Handle_String__ee97::new(__eql),
            &{ __a },
        );
        __hash_table_c9aa::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_FunctionSig_85d3 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_FunctionSig,
        __eql: equal_to_FunctionSig,
        __a: ZoneAllocator_747b,
    ) {
        (*this).__table_ = __hash_table_e5af::new(
            &__unordered_map_hasher_FunctionSig_6a15::new(__hf),
            &__unordered_map_equal_FunctionSig_5abb::new(__eql),
            &{ __a },
        );
        __hash_table_e5af::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_FeedbackSource_0edb {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: FeedbackSource_Hash,
        __eql: FeedbackSource_Equal,
        __a: ZoneAllocator_85a7,
    ) {
        (*this).__table_ = __hash_table_789d::new(
            &__unordered_map_hasher_FeedbackSource_a10a::new(__hf),
            &__unordered_map_equal_FeedbackSource_654c::new(__eql),
            &{ __a },
        );
        __hash_table_789d::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_FrameStateInput_8047 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: InstructionSelector_FrameStateInput_Hash,
        __eql: InstructionSelector_FrameStateInput_Equal,
        __a: ZoneAllocator_f9ef,
    ) {
        (*this).__table_ = __hash_table_d59b::new(
            &__unordered_map_hasher_FrameStateInput_64b4::new(__hf),
            &__unordered_map_equal_FrameStateInput_1220::new(__eql),
            &{ __a },
        );
        __hash_table_d59b::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_Node_ptr_bool_2f43 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_Node_ptr,
        __eql: equal_to_Node_ptr,
        __a: ZoneAllocator_pair_const_Node_ptr_bool,
    ) {
        (*this).__table_ = __hash_table_6669::new(
            &__unordered_map_hasher_Node_ptr_965e::new(__hf),
            &__unordered_map_equal_Node_ptr_3fcf::new(__eql),
            &{ __a },
        );
        __hash_table_6669::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_Node_ptr_i32_78a0 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_Node_ptr,
        __eql: equal_to_Node_ptr,
        __a: ZoneAllocator_pair_const_Node_ptr_i32,
    ) {
        (*this).__table_ = __hash_table_327a::new(
            &__unordered_map_hasher_Node_ptr_9d70::new(__hf),
            &__unordered_map_equal_Node_ptr_9cc4::new(__eql),
            &{ __a },
        );
        __hash_table_327a::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_Node_ptr_6cb6 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_Node_ptr,
        __eql: equal_to_Node_ptr,
        __a: ZoneAllocator_e4eb,
    ) {
        (*this).__table_ = __hash_table_e1fc::new(
            &__unordered_map_hasher_Node_ptr_db87::new(__hf),
            &__unordered_map_equal_Node_ptr_5bfc::new(__eql),
            &{ __a },
        );
        __hash_table_e1fc::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_e2e3 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: PropertyAccessTarget_Hash,
        __eql: PropertyAccessTarget_Equal,
        __a: ZoneAllocator_5c1b,
    ) {
        (*this).__table_ = __hash_table_4784::new(
            &__unordered_map_hasher_6537::new(__hf),
            &__unordered_map_equal_5c4d::new(__eql),
            &{ __a },
        );
        __hash_table_4784::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_RpoNumber_8105 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: GapJumpRecord_RpoNumberHash,
        __eql: equal_to_RpoNumber,
        __a: ZoneAllocator_292a,
    ) {
        (*this).__table_ = __hash_table_5e05::new(
            &__unordered_map_hasher_RpoNumber_d1d5::new(__hf),
            &__unordered_map_equal_RpoNumber_cf4e::new(__eql),
            &{ __a },
        );
        __hash_table_5e05::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_OpIndex_a721 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_OpIndex,
        __eql: equal_to_OpIndex,
        __a: ZoneAllocator_6a00,
    ) {
        (*this).__table_ = __hash_table_1199::new(
            &__unordered_map_hasher_OpIndex_8716::new(__hf),
            &__unordered_map_equal_OpIndex_dde8::new(__eql),
            &{ __a },
        );
        __hash_table_1199::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_OpIndex_88f0 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_OpIndex,
        __eql: equal_to_OpIndex,
        __a: ZoneAllocator_0afe,
    ) {
        (*this).__table_ = __hash_table_8204::new(
            &__unordered_map_hasher_OpIndex_26e2::new(__hf),
            &__unordered_map_equal_OpIndex_4d82::new(__eql),
            &{ __a },
        );
        __hash_table_8204::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_OpIndex_17ef {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_OpIndex,
        __eql: equal_to_OpIndex,
        __a: ZoneAllocator_pair_const_OpIndex_PackNode_ptr,
    ) {
        (*this).__table_ = __hash_table_fd5f::new(
            &__unordered_map_hasher_OpIndex_8a9a::new(__hf),
            &__unordered_map_equal_OpIndex_6705::new(__eql),
            &{ __a },
        );
        __hash_table_fd5f::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_OpIndex_BaseData_1ecf {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_OpIndex,
        __eql: equal_to_OpIndex,
        __a: internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f,
    ) {
        (*this).__table_ = __hash_table_212d::new(
            &__unordered_map_hasher_OpIndex_8a5a::new(__hf),
            &__unordered_map_equal_OpIndex_b622::new(__eql),
            &{ __a },
        );
        __hash_table_212d::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_OpIndex_5fec {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_OpIndex,
        __eql: equal_to_OpIndex,
        __a: ZoneAllocator_pair_const_OpIndex_ValueType,
    ) {
        (*this).__table_ = __hash_table_d854::new(
            &__unordered_map_hasher_OpIndex_a30a::new(__hf),
            &__unordered_map_equal_OpIndex_bedd::new(__eql),
            &{ __a },
        );
        __hash_table_d854::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_58b8 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_WasmMemoryAddress,
        __eql: equal_to_WasmMemoryAddress,
        __a: ZoneAllocator_2d93,
    ) {
        (*this).__table_ = __hash_table_c325::new(
            &__unordered_map_hasher_25ee::new(__hf),
            &__unordered_map_equal_53b6::new(__eql),
            &{ __a },
        );
        __hash_table_c325::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_c887 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: hash_InlinedAllocation_ptr,
        __eql: equal_to_InlinedAllocation_ptr,
        __a: ZoneAllocator_3b55,
    ) {
        (*this).__table_ = __hash_table_3ef3::new(
            &__unordered_map_hasher_eef7::new(__hf),
            &__unordered_map_equal_1372::new(__eql),
            &{ __a },
        );
        __hash_table_3ef3::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_const_LoadOp_ptr_bb07 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const LoadOp) -> *mut *const Simd128ReplaceLaneOp {
        &raw mut (*__hash_table_bdc2::__emplace_unique_739a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_LoadOp_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_ab8d {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const Simd128ReplaceLaneOp) -> *mut OpIndex {
        &raw mut (*__hash_table_5701::__emplace_unique_5925(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Simd128ReplaceLaneOp_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_53e1 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const BasicBlock) -> *mut *const BasicBlock {
        &raw mut (*__hash_table_f629::__emplace_unique_366b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_5cfdd(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_3226 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const BasicBlock) -> *mut vector_const_NodeBase_ptr {
        &raw mut (*__hash_table_5c9d::__emplace_unique_1a78(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_5cfdd(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_445e {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const BasicBlock) -> *mut vector_GeneratorSplitEdge {
        &raw mut (*__hash_table_2bfe::__emplace_unique_c9df(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_5cfdd(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_8680 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const BasicBlock) -> *mut *mut Block {
        &raw mut (*__hash_table_35a9::__emplace_unique_75ec(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_5cfdd(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    pub unsafe fn __Cr_op_index_DeoptFrame_ptr_ref_ad400(this: *mut Self, __k: *const *const DeoptFrame) -> *mut i32 {
        &raw mut (*__hash_table_bb43::__emplace_unique_a55a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_DeoptFrame_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_b376 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const NodeBase) -> *mut *const BasicBlock {
        &raw mut (*__hash_table_d164::__emplace_unique_a3b8(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NodeBase_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_fc36 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const NodeBase) -> *mut OpIndex {
        &raw mut (*__hash_table_cd96::__emplace_unique_ba5e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NodeBase_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_const_VirtualObject_ptr_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const VirtualObject) -> *mut i32 {
        &raw mut (*__hash_table_4b63::__emplace_unique_83c9(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_VirtualObject_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9650 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const WasmCode) -> *mut unique_ptr_DebugSideTable {
        &raw mut (*__hash_table_1052::__emplace_unique_c2b4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_WasmCode_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__hash_table_89cd::__emplace_unique_0514(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_8315 {
    pub unsafe fn __Cr_op_index_i32_ref_f5630(
        this: *mut Self,
        __k: *const i32,
    ) -> *mut map_i32_V8InspectorSessionImpl_ptr {
        &raw mut (*__hash_table_9b5e::__emplace_unique_76b1(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_shared_ptr_InjectedScript {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut shared_ptr_InjectedScript {
        &raw mut (*__hash_table_d806::__emplace_unique_3888(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_shared_ptr_InspectedContext {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut shared_ptr_InspectedContext {
        &raw mut (*__hash_table_9c3e::__emplace_unique_ad08(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_e97c {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut unique_ptr_b4f2 {
        &raw mut (*__hash_table_0ff6::__emplace_unique_2958(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_vector_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut vector_i32 {
        &raw mut (*__hash_table_e7d5::__emplace_unique_978d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Global_Value {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut Global_Value {
        &raw mut (*__hash_table_9597::__emplace_unique_bac3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_SmallVector_i32_32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut SmallVector_i32_32 {
        &raw mut (*__hash_table_ff4b::__emplace_unique_7993(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Handle_ScopeInfo {
    pub unsafe fn __Cr_op_index_i32_ref_891ba(this: *mut Self, __k: *const i32) -> *mut Handle_ScopeInfo {
        &raw mut (*__hash_table_252c::__emplace_unique_c2ab(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Node_ptr_6f58 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut Node {
        &raw mut (*__hash_table_fd44::__emplace_unique_7bc0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_String16 {
    pub unsafe fn __Cr_op_index_i32_ref_5b452(this: *mut Self, __k: *const i32) -> *mut String16 {
        &raw mut (*__hash_table_efee::__emplace_unique_0941(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_isize_Node_ptr_dfcb {
    pub unsafe fn op_index(this: *mut Self, __k: *const isize) -> *mut *mut Node {
        &raw mut (*__hash_table_b6ed::__emplace_unique_ae4a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_isize_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_i32_i8_0fc6 {
    pub unsafe fn op_index(this: *mut Self, __k: *const pair_i32_i8) -> *mut *mut Node {
        &raw mut (*__hash_table_d300::__emplace_unique_4d3a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_pair_i32_i8_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_isize_i8_38fc {
    pub unsafe fn op_index(this: *mut Self, __k: *const pair_isize_i8) -> *mut *mut Node {
        &raw mut (*__hash_table_ee5b::__emplace_unique_49cf(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_pair_isize_i8_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_i32 {
    pub unsafe fn __Cr_op_index_string_ref_b0cf9(this: *mut Self, __k: *const string) -> *mut i32 {
        &raw mut (*__hash_table_1c7b::__emplace_unique_cc5e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_Builtin {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut Builtin {
        &raw mut (*__hash_table_c338::__emplace_unique_0c33(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_c5d1 {
    pub unsafe fn op_index(
        this: *mut Self,
        __k: *const tuple_ValueNode_ptr_i32,
    ) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        &raw mut (*__hash_table_a41f::__emplace_unique_bb1e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_tuple_ValueNode_ptr_i32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_vector_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_4f449(this: *mut Self, __k: *const u32) -> *mut vector_u32 {
        &raw mut (*__hash_table_1832::__emplace_unique_e888(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_5c9f {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut *mut ZoneList_CharacterRange {
        &raw mut (*__hash_table_1a49::__emplace_unique_86d4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    pub unsafe fn __Cr_op_index_u32_ref_d1f87(this: *mut Self, __k: *const u32) -> *mut FunctionTypeFeedback {
        &raw mut (*__hash_table_12b4::__emplace_unique_1737(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_unique_ptr_i8_array {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut unique_ptr_i8_array {
        &raw mut (*__hash_table_660f::__emplace_unique_c658(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_vector_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut vector_usize {
        &raw mut (*__hash_table_1382::__emplace_unique_dc94(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_weak_ptr_AsyncStackTrace {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut weak_ptr_AsyncStackTrace {
        &raw mut (*__hash_table_00f3::__emplace_unique_bafa(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut usize {
        &raw mut (*__hash_table_c4d3::__emplace_unique_ae62(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_Cancelable_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut *mut Cancelable {
        &raw mut (*__hash_table_7d97::__emplace_unique_2923(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_JSDispatchHandle_u32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const JSDispatchHandle) -> *mut u32 {
        &raw mut (*__hash_table_87dd::__emplace_unique_67a1(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_JSDispatchHandle_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Builtin_u32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        &raw mut (*__hash_table_1242::__emplace_unique_dbb0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Builtin_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Builtin_Cluster_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const Builtin) -> *mut *mut Cluster {
        &raw mut (*__hash_table_03b9::__emplace_unique_dae3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Builtin_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_0420 {
    pub unsafe fn op_index(this: *mut Self, __k: *const Handle_HeapObject) -> *mut usize {
        &raw mut (*__hash_table_203c::__emplace_unique_eaa0(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Handle_HeapObject_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_InstanceType_fa78 {
    pub unsafe fn __Cr_op_index_InstanceType_ref_33b21(
        this: *mut Self,
        __k: *const InstanceType,
    ) -> *mut unordered_map_string_i32 {
        &raw mut (*__hash_table_ef08::__emplace_unique_9f47(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_InstanceType_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Isolate_ptr_ab09 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Isolate) -> *mut unique_ptr_IsolateInfo {
        &raw mut (*__hash_table_a850::__emplace_unique_3b45(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_515fb(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Isolate_ptr_a0ef {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Isolate) -> *mut *mut WasmGCForegroundTask {
        &raw mut (*__hash_table_497d::__emplace_unique_0dbc(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_515fb(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_37f5f(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut DebugInfoImpl_PerIsolateDebugData {
        &raw mut (*__hash_table_b4cd::__emplace_unique_a951(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_515fb(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_MemoryChunk_ptr_0661 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut MemoryChunk) -> *mut vector_pair_usize_usize {
        &raw mut (*__hash_table_43eb::__emplace_unique_cc8b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_MemoryChunk_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_MutablePage_ptr_d661 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut MutablePage) -> *mut unique_ptr_TypedSlots {
        &raw mut (*__hash_table_6725::__emplace_unique_697a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_MutablePage_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Node_ptr_bool_2f43 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Node) -> *mut bool {
        &raw mut (*__hash_table_6669::__emplace_unique_3547(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Node_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Node_ptr_i32_78a0 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Node) -> *mut i32 {
        &raw mut (*__hash_table_327a::__emplace_unique_238c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Node_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_OpIndex_17ef {
    pub unsafe fn op_index(this: *mut Self, __k: *const OpIndex) -> *mut *mut PackNode {
        &raw mut (*__hash_table_fd5f::__emplace_unique_f5af(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_OpIndex_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Bytecode_ba85 {
    pub unsafe fn op_index(this: *mut Self, __k: *const Bytecode) -> *mut unique_ptr_BytecodeSequenceNode {
        &raw mut (*__hash_table_03b1::__emplace_unique_1a51(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Bytecode_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_08be {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut AsyncCompileJob) -> *mut unique_ptr_AsyncCompileJob {
        &raw mut (*__hash_table_5f4a::__emplace_unique_b02c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_AsyncCompileJob_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_a457 {
    pub unsafe fn op_index(this: *mut Self, __k: *const ImportWrapperCacheKey) -> *mut weak_ptr_WasmWrapperHandle {
        &raw mut (*__hash_table_0bbf::__emplace_unique_75f9(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_ImportWrapperCacheKey_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_9eca {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut NativeModule) -> *mut unique_ptr_NativeModuleInfo {
        &raw mut (*__hash_table_c6ac::__emplace_unique_18bf(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NativeModule_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_60a2 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut NativeModule) -> *mut vector_WasmCode_ptr {
        &raw mut (*__hash_table_16e8::__emplace_unique_238e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NativeModule_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_395a6(
        this: *mut Self,
        __k: *const *mut NativeModule,
    ) -> *mut WasmEngine_IsolateInfo_CodeToLogPerModule {
        &raw mut (*__hash_table_8b75::__emplace_unique_1b88(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NativeModule_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_8abc {
    pub unsafe fn op_index(this: *mut Self, __k: *const StackEntryWrapperCacheKey) -> *mut weak_ptr_WasmWrapperHandle {
        &raw mut (*__hash_table_0adc::__emplace_unique_b154(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_StackEntryWrapperCacheKey_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_4913 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut shared_ptr_V8DebuggerScript {
        &raw mut (*__hash_table_64e0::__emplace_unique_0ace(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_ce82 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut unique_ptr_Global_Script {
        &raw mut (*__hash_table_011e::__emplace_unique_0ec5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_unique_ptr_Value {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut unique_ptr_Value {
        &raw mut (*__hash_table_4568::__emplace_unique_a936(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_unordered_set_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut unordered_set_i32 {
        &raw mut (*__hash_table_377b::__emplace_unique_3578(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_vector_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut vector_i32 {
        &raw mut (*__hash_table_9ebc::__emplace_unique_6aee(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_vector_pair_i32_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut vector_pair_i32_i32 {
        &raw mut (*__hash_table_3f4f::__emplace_unique_97a1(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_PropertyPreview_ptr {
    pub unsafe fn __Cr_op_index_String16_ref_567cd(this: *mut Self, __k: *const String16) -> *mut *mut PropertyPreview {
        &raw mut (*__hash_table_36f8::__emplace_unique_64d2(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_V8DebuggerAgentImpl_ptr_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut V8DebuggerAgentImpl) -> *mut i32 {
        &raw mut (*__hash_table_fffa::__emplace_unique_f4bc(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_V8DebuggerAgentImpl_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_V8RuntimeAgentImpl_ptr_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut V8RuntimeAgentImpl) -> *mut i32 {
        &raw mut (*__hash_table_4873::__emplace_unique_45b7(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_V8RuntimeAgentImpl_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_void_ptr_c863 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut rt::c_void) -> *mut weak_ptr_AsyncStackTrace {
        &raw mut (*__hash_table_9b45::__emplace_unique_38c3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_void_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_const_DeoptFrame_ptr_i32 {
    pub unsafe fn __Cr_op_index_DeoptFrame_ptr_ref_2a87b(this: *mut Self, __k: *mut *const DeoptFrame) -> *mut i32 {
        &raw mut (*__hash_table_bb43::__emplace_unique_c7e4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_const_DeoptFrame_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_8315 {
    pub unsafe fn __Cr_op_index_i32_ref_c22ff(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut map_i32_V8InspectorSessionImpl_ptr {
        &raw mut (*__hash_table_9b5e::__emplace_unique_a5b5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Handle_Object {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut Handle_Object {
        &raw mut (*__hash_table_c7da::__emplace_unique_08db(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Handle_ScopeInfo {
    pub unsafe fn __Cr_op_index_i32_ref_f435e(this: *mut Self, __k: *mut i32) -> *mut Handle_ScopeInfo {
        &raw mut (*__hash_table_252c::__emplace_unique_537c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Tagged_ScopeInfo {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut Tagged_ScopeInfo {
        &raw mut (*__hash_table_f5f8::__emplace_unique_177b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_a718 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        &raw mut (*__hash_table_ee0a::__emplace_unique_313f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_Variable_3ca3 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut Variable {
        &raw mut (*__hash_table_ab3d::__emplace_unique_c4af(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_pair_i32_i32_i32_f161 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut pair_i32_i32) -> *mut i32 {
        &raw mut (*__hash_table_4086::__emplace_unique_f52f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_pair_i32_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_i32 {
    pub unsafe fn __Cr_op_index_string_ref_53ee8(this: *mut Self, __k: *mut string) -> *mut i32 {
        &raw mut (*__hash_table_1c7b::__emplace_unique_0c7d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_vector_Flag_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut vector_Flag_ptr {
        &raw mut (*__hash_table_101e::__emplace_unique_ea0f(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_InstanceType {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut InstanceType {
        &raw mut (*__hash_table_4b22::__emplace_unique_729d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_vector_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_ffdcb(this: *mut Self, __k: *mut u32) -> *mut vector_u32 {
        &raw mut (*__hash_table_1832::__emplace_unique_8b0a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_5e6c6(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*__hash_table_6d31::__emplace_unique_6f86(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    pub unsafe fn __Cr_op_index_u32_ref_776f5(this: *mut Self, __k: *mut u32) -> *mut FunctionTypeFeedback {
        &raw mut (*__hash_table_12b4::__emplace_unique_9390(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9ed4 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut CodeEntryAndPosition) -> *mut *mut ProfileNode {
        &raw mut (*__hash_table_2945::__emplace_unique_e736(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_CodeEntryAndPosition(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_InstanceType_fa78 {
    pub unsafe fn __Cr_op_index_InstanceType_ref_57962(
        this: *mut Self,
        __k: *mut InstanceType,
    ) -> *mut unordered_map_string_i32 {
        &raw mut (*__hash_table_ef08::__emplace_unique_ea02(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_InstanceType(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Isolate_ptr_PerIsolateDebugData {
    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_82da0(
        this: *mut Self,
        __k: *mut *mut Isolate,
    ) -> *mut DebugInfoImpl_PerIsolateDebugData {
        &raw mut (*__hash_table_b4cd::__emplace_unique_106c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Isolate_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_MutablePage_ptr_55cf {
    pub unsafe fn op_index(this: *mut Self, __k: *mut *mut MutablePage) -> *mut isize {
        &raw mut (*__hash_table_2024::__emplace_unique_7679(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_MutablePage_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_OpIndex_5fec {
    pub unsafe fn op_index(this: *mut Self, __k: *mut OpIndex) -> *mut ValueType {
        &raw mut (*__hash_table_d854::__emplace_unique_9d89(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_OpIndex(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_c2ff {
    pub unsafe fn op_index(this: *mut Self, __k: *mut *mut NativeModule) -> *mut vector_WeakScriptHandle {
        &raw mut (*__hash_table_1e69::__emplace_unique_cfc7(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NativeModule_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_NativeModule_ptr_b21d {
    pub unsafe fn __Cr_op_index_NativeModule_ptr_ref_7fea4(
        this: *mut Self,
        __k: *mut *mut NativeModule,
    ) -> *mut WasmEngine_IsolateInfo_CodeToLogPerModule {
        &raw mut (*__hash_table_8b75::__emplace_unique_f1f5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_NativeModule_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_String16_PropertyPreview_ptr {
    pub unsafe fn __Cr_op_index_String16_ref_2329e(this: *mut Self, __k: *mut String16) -> *mut *mut PropertyPreview {
        &raw mut (*__hash_table_36f8::__emplace_unique_8b07(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_String16(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_set_Builtin {
    pub unsafe fn at(this: *mut Self, __k: *const i32) -> *mut set_Builtin {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_045e_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_Builtin_f708 {
    pub unsafe fn at(this: *mut Self, __k: *const Builtin) -> *mut unordered_map_i32_set_Builtin {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_7f9e_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_Builtin_CallProbabilities {
    pub unsafe fn at(this: *mut Self, __k: *const Builtin) -> *mut CallProbabilities {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_49b6_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_Builtin_u32 {
    pub unsafe fn at(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_56fe_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_c887 {
    pub unsafe fn at(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
    ) -> *mut *mut ZoneUnorderedSet_InlinedAllocation_ptr {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_78e1_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_ValueNode_ptr_VirtualObject_ptr {
    pub unsafe fn at(this: *mut Self, __k: *const *mut ValueNode) -> *mut *mut VirtualObject {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_9cec_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_String16_4913 {
    pub unsafe fn at(this: *mut Self, __k: *const String16) -> *mut shared_ptr_V8DebuggerScript {
        let i = Self::find(this, __k);
        if op_eq___hash_map_iterator_b1e8_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

impl unordered_map_i32_set_Builtin {
    pub unsafe fn at_const(this: *const Self, __k: *const i32) -> *const set_Builtin {
        let i = Self::find_const(this, __k);
        if op_eq___hash_map_const_iterator_c9fb_ref(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl unordered_map_u32_FunctionTypeFeedback {
    pub unsafe fn at(this: *const Self, __k: *const u32) -> *const FunctionTypeFeedback {
        let i = Self::find_const(this, __k);
        if op_eq___hash_map_const_iterator_0c72_ref(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl unordered_map_usize_usize {
    pub unsafe fn at(this: *const Self, __k: *const usize) -> *const usize {
        let i = Self::find_const(this, __k);
        if op_eq___hash_map_const_iterator_1177_ref(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

impl CallProbabilities {
    pub unsafe fn at(this: *const Self, __k: *const Builtin) -> *const CallProbability {
        let i = Self::find(this, __k);
        if op_eq___hash_map_const_iterator_724f_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_multimap_Isolate_ptr_CpuProfiler_ptr {
    pub __table_: __hash_table_0467,
}

impl unordered_multimap_Isolate_ptr_CpuProfiler_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0467::new() } }

    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_b4fd(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut *mut CpuProfiler,
    ) -> __hash_map_iterator_d6da {
        __hash_map_iterator_d6da::new(__hash_table_0467::__emplace_multi_Isolate_ptr_ref_d6ab(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_d6da) -> __hash_map_iterator_d6da {
        __hash_map_iterator_d6da::new(__hash_table_0467::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_172c::new(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const *mut Isolate) -> pair_cad7 {
        pair_cad7::new_9291(__hash_table_0467::__equal_range_multi_Isolate_ptr(&raw mut (*this).__table_, __k))
    }
}
