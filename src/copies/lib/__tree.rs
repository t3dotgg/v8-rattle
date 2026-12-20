// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::include::v8_isolate::Isolate;
use crate::lib::__functional::operations::{__Cr_less_755af, __Cr_less_8c751, __Cr_less_Segment_8b330};
use crate::lib::__iterator::next::__Cr_next_T_isize_28_3408b;
use crate::lib::__memory::allocator::{
    __Cr_allocator_Segment_030b8, allocator, allocator_28b7, allocator_37d1, allocator_4deb, allocator_54da,
    allocator_55cf, allocator_9b4d, allocator___tree_node_String16_void_ptr, allocator___tree_node_usize_void_ptr,
    allocator_beea, allocator_c2e5, allocator_c6d6, allocator_ce6d, allocator_dbf3, allocator_e916, allocator_ecf5,
    allocator_f4fb, allocator_f909,
};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_2567};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_T_43_8b96b, __Cr___construct_at_T_T_T_43_989d1, __Cr___construct_at_T_T_T_T_43_41f59,
    __Cr___construct_at_T_T_T_T_43_a0e8f, __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_a74bf,
    __construct_at___tree_node___value_type_i32_i32_void_ptr_ptr,
};
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, __Cr___static_fancy_pointer_cast_T_245_ec713,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_017f_9017f, __Cr_unique_ptr_473f_6473f, __Cr_unique_ptr_4b0b_34b0b, __Cr_unique_ptr_6888_a6888,
    __Cr_unique_ptr_794c_e794c, __Cr_unique_ptr_8323_18323, __Cr_unique_ptr_8b37_18b37, __Cr_unique_ptr_905f_f905f,
    __Cr_unique_ptr_9ae0_79ae0, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_a04f_ba04f, __Cr_unique_ptr_a96e_7a96e,
    __Cr_unique_ptr_d73f_6d73f, __Cr_unique_ptr_e533_5e533, unique_ptr_0150, unique_ptr_03cb, unique_ptr_047b,
    unique_ptr_0a24, unique_ptr_0c3a, unique_ptr_0dca, unique_ptr_0e3c, unique_ptr_0eaf, unique_ptr_111b,
    unique_ptr_1328, unique_ptr_1365, unique_ptr_1716, unique_ptr_19c8, unique_ptr_1a91, unique_ptr_23fa,
    unique_ptr_242f, unique_ptr_2497, unique_ptr_25a2, unique_ptr_2770, unique_ptr_28d4, unique_ptr_295d,
    unique_ptr_2a29, unique_ptr_3180, unique_ptr_33c8, unique_ptr_342a, unique_ptr_3498, unique_ptr_34a6,
    unique_ptr_34c8, unique_ptr_375e, unique_ptr_3936, unique_ptr_426b, unique_ptr_4346, unique_ptr_44a9,
    unique_ptr_477b, unique_ptr_4861, unique_ptr_4d60, unique_ptr_500e, unique_ptr_50b2, unique_ptr_5794,
    unique_ptr_5875, unique_ptr_5b85, unique_ptr_5eac, unique_ptr_5f82, unique_ptr_62dd, unique_ptr_6581,
    unique_ptr_6601, unique_ptr_67ac, unique_ptr_6bcb, unique_ptr_717e, unique_ptr_7285, unique_ptr_73d9,
    unique_ptr_759b, unique_ptr_7662, unique_ptr_778c, unique_ptr_7944, unique_ptr_7dab, unique_ptr_7df9,
    unique_ptr_7e73, unique_ptr_7f10, unique_ptr_82cb, unique_ptr_85d2, unique_ptr_8cd4, unique_ptr_9452,
    unique_ptr_9537, unique_ptr_9896, unique_ptr_9a34, unique_ptr_9d21, unique_ptr_AllocationNode,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_Location, unique_ptr_ProtocolPromiseHandler, unique_ptr_WasmCode,
    unique_ptr_a31d, unique_ptr_aae5, unique_ptr_adb2, unique_ptr_b0cd, unique_ptr_b35b, unique_ptr_b3ae,
    unique_ptr_b46c, unique_ptr_b471, unique_ptr_b5a4, unique_ptr_b609, unique_ptr_bd73, unique_ptr_bdbe,
    unique_ptr_c2de, unique_ptr_c33c, unique_ptr_c3a5, unique_ptr_cba8, unique_ptr_cd43, unique_ptr_cd51,
    unique_ptr_d0c5, unique_ptr_d35e, unique_ptr_d557, unique_ptr_d598, unique_ptr_d5b1, unique_ptr_d6de,
    unique_ptr_dc55, unique_ptr_ddfa, unique_ptr_e039, unique_ptr_e32e, unique_ptr_e57e, unique_ptr_e764,
    unique_ptr_ea6c, unique_ptr_f057, unique_ptr_f3ae, unique_ptr_f3c8, unique_ptr_f40c, unique_ptr_f54d,
    unique_ptr_f795, unique_ptr_f7b4, unique_ptr_fae6, unique_ptr_faec,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078_790c6,
    __Cr___tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090_eeab6,
    __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_b6845,
    __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_f1243,
    __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1090_6a1aa,
    __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1090_ac88a, __Cr___tree_node_51565,
    __Cr___tree_node_Segment_void_ptr_b157e, __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_eq_T_T_e4bd9,
    __Cr_op_ne_T_T_76893, __Cr_op_ne_T_T_a0ca9, __tree_02d0,
    __tree_02d0___emplace_unique_ValueNode_ptr_ref_NodeUse_Lambda_1078,
    __tree_02d0___emplace_unique_ValueNode_ptr_ref_NodeUse_Lambda_1090, __tree_0a02,
    __tree_0a02___emplace_unique_String16_ref_unique_ptr_Location_Lambda_1078,
    __tree_0a02___emplace_unique_String16_ref_unique_ptr_Location_Lambda_1090, __tree_0a02___tree_deleter, __tree_0adf,
    __tree_0adf___emplace_unique_9f58_Lambda_1078, __tree_0adf___emplace_unique_9f58_Lambda_1090, __tree_0e2a,
    __tree_0e2a___emplace_unique_pair_const_usize_RangeStack_Lambda_1078,
    __tree_0e2a___emplace_unique_pair_const_usize_RangeStack_Lambda_1090, __tree_108d,
    __tree_108d___emplace_unique_7a85_Lambda_1078, __tree_108d___emplace_unique_7a85_Lambda_1090, __tree_10dd,
    __tree_10dd___emplace_unique_RootIndex_ref_39aa_Lambda_1078,
    __tree_10dd___emplace_unique_RootIndex_ref_39aa_Lambda_1090, __tree_141c,
    __tree_141c___emplace_unique_82d9_Lambda_1078, __tree_141c___emplace_unique_82d9_Lambda_1090,
    __tree_141c___emplace_unique_pair_const_OpIndex_usize_Lambda_1078,
    __tree_141c___emplace_unique_pair_const_OpIndex_usize_Lambda_1090, __tree_1444,
    __tree_1444___emplace_unique_i32_ref_OsrScopeState_ref_Lambda_1078,
    __tree_1444___emplace_unique_i32_ref_OsrScopeState_ref_Lambda_1090, __tree_165f,
    __tree_165f___emplace_unique_Handle_SourceTextModule_Lambda_1078,
    __tree_165f___emplace_unique_Handle_SourceTextModule_Lambda_1090, __tree_16d0,
    __tree_16d0___emplace_unique_Tagged_AccessorPair_ref_Lambda_1078,
    __tree_16d0___emplace_unique_Tagged_AccessorPair_ref_Lambda_1090, __tree_1744,
    __tree_1744___emplace_unique_10e3_Lambda_1078, __tree_1744___emplace_unique_10e3_Lambda_1090,
    __tree_1744___tree_deleter, __tree_203a, __tree_22e9, __tree_22e9___emplace_unique_1746_Lambda_1078,
    __tree_22e9___emplace_unique_1746_Lambda_1090, __tree_22e9___emplace_unique_9976_Lambda_1078,
    __tree_22e9___emplace_unique_9976_Lambda_1090, __tree_22e9___insert_range_unique_cc9b_Lambda_1186,
    __tree_22e9___insert_range_unique_cc9b_Lambda_1202, __tree_25a5,
    __tree_25a5___emplace_unique_pair_const_i32_ContextScopeInfo_Lambda_1078,
    __tree_25a5___emplace_unique_pair_const_i32_ContextScopeInfo_Lambda_1090, __tree_2817,
    __tree_2817___emplace_unique_0aa3_Lambda_1078, __tree_2817___emplace_unique_0aa3_Lambda_1090, __tree_2d39,
    __tree_2d39___copy_assign_tree_Lambda_1656, __tree_2d39___copy_assign_tree_Lambda_1657,
    __tree_2d39___copy_construct_tree_Lambda, __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078,
    __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090, __tree_2d39___tree_deleter, __tree_315e,
    __tree_315e___emplace_unique_e50d_Lambda_1078, __tree_315e___emplace_unique_e50d_Lambda_1090,
    __tree_315e___tree_deleter, __tree_32b9, __tree_32b9___emplace_unique_5dc0_Lambda_1078,
    __tree_32b9___emplace_unique_5dc0_Lambda_1090, __tree_3773, __tree_3773___emplace_unique_3aff_Lambda_1078,
    __tree_3773___emplace_unique_3aff_Lambda_1090, __tree_3773___emplace_unique_8a05_Lambda_1078,
    __tree_3773___emplace_unique_8a05_Lambda_1090, __tree_3773___emplace_unique_Block_ptr_ref_0d04_Lambda_1078,
    __tree_3773___emplace_unique_Block_ptr_ref_0d04_Lambda_1090,
    __tree_3773___emplace_unique_Suspend_ptr_ref_30ca_Lambda_1078,
    __tree_3773___emplace_unique_Suspend_ptr_ref_30ca_Lambda_1090,
    __tree_3773___emplace_unique_Throw_ptr_ref_02a7_Lambda_1078,
    __tree_3773___emplace_unique_Throw_ptr_ref_02a7_Lambda_1090, __tree_394d, __tree_394d___tree_deleter, __tree_3988,
    __tree_3988___emplace_unique_usize_ref_72c2_Lambda_1078, __tree_3988___emplace_unique_usize_ref_72c2_Lambda_1090,
    __tree_3988___tree_deleter, __tree_3bfc, __tree_3bfc___emplace_unique_u32_ref_2b5d_Lambda_1078,
    __tree_3bfc___emplace_unique_u32_ref_2b5d_Lambda_1090, __tree_3bfc___emplace_unique_u32_ref_845d_Lambda_1078,
    __tree_3bfc___emplace_unique_u32_ref_845d_Lambda_1090, __tree_3d9c,
    __tree_3d9c___emplace_unique_pair_pair_isize_isize_i32_Lambda_1078,
    __tree_3d9c___emplace_unique_pair_pair_isize_isize_i32_Lambda_1090, __tree_3e43,
    __tree_3e43___emplace_unique_const_AstModuleRequest_ptr_Lambda_1078,
    __tree_3e43___emplace_unique_const_AstModuleRequest_ptr_Lambda_1090, __tree_40f9,
    __tree_40f9___emplace_unique_tuple_ValueNode_ptr_i32_ref_Lambda_1078,
    __tree_40f9___emplace_unique_tuple_ValueNode_ptr_i32_ref_Lambda_1090,
    __tree_40f9___insert_range_unique_bcda_Lambda_1186, __tree_40f9___insert_range_unique_bcda_Lambda_1202,
    __tree_41f9, __tree_41f9___emplace_unique_a1c7_Lambda_1078, __tree_41f9___emplace_unique_a1c7_Lambda_1090,
    __tree_4209, __tree_4209___tree_deleter, __tree_42da, __tree_42da___emplace_unique_8661_Lambda_1078,
    __tree_42da___emplace_unique_8661_Lambda_1090, __tree_44a0,
    __tree_44a0___emplace_unique_MoveKey_ref_Dummy_Lambda_1078,
    __tree_44a0___emplace_unique_MoveKey_ref_Dummy_Lambda_1090, __tree_44c8,
    __tree_44c8___emplace_unique_f8c4_Lambda_1078, __tree_44c8___emplace_unique_f8c4_Lambda_1090, __tree_4858,
    __tree_4858___emplace_unique_39ec_Lambda_1078, __tree_4858___emplace_unique_39ec_Lambda_1090, __tree_48ae,
    __tree_48ae___insert_range_unique_ff2c_Lambda_1186, __tree_48ae___insert_range_unique_ff2c_Lambda_1202,
    __tree_495b, __tree_495b___emplace_unique_isize_ref_cacc_Lambda_1078,
    __tree_495b___emplace_unique_isize_ref_cacc_Lambda_1090, __tree_495b___tree_deleter, __tree_4a9c, __tree_4b89,
    __tree_4b89___emplace_unique_7402_Lambda_1078, __tree_4b89___emplace_unique_7402_Lambda_1090,
    __tree_4b89___emplace_unique_Tagged_Smi_ref_u32_Lambda_1078,
    __tree_4b89___emplace_unique_Tagged_Smi_ref_u32_Lambda_1090, __tree_4d58,
    __tree_4d58___emplace_unique_7c99_Lambda_1078, __tree_4d58___emplace_unique_7c99_Lambda_1090,
    __tree_4d58___emplace_unique_u32_ref_8a1a_Lambda_1078, __tree_4d58___emplace_unique_u32_ref_8a1a_Lambda_1090,
    __tree_4dd3, __tree_4dd3___emplace_hint_unique_usize_unique_ptr_WasmCode_Lambda_1109,
    __tree_4dd3___emplace_hint_unique_usize_unique_ptr_WasmCode_Lambda_1122, __tree_4dd3___tree_deleter, __tree_4e81,
    __tree_4e81___emplace_unique_u32_ref_Zone_ptr_ref_Lambda_1078,
    __tree_4e81___emplace_unique_u32_ref_Zone_ptr_ref_Lambda_1090, __tree_5132,
    __tree_5132___emplace_unique_d98d_Lambda_1078, __tree_5132___emplace_unique_d98d_Lambda_1090,
    __tree_5132___tree_deleter, __tree_51c6, __tree_51c6___emplace_unique_172d_Lambda_1078,
    __tree_51c6___emplace_unique_172d_Lambda_1090, __tree_52ea, __tree_52ea___emplace_unique_e2f4_Lambda_1078,
    __tree_52ea___emplace_unique_e2f4_Lambda_1090, __tree_52ea___emplace_unique_f63e_Lambda_1078,
    __tree_52ea___emplace_unique_f63e_Lambda_1090, __tree_52ea___emplace_unique_pair_Node_ptr_FieldInfo_Lambda_1078,
    __tree_52ea___emplace_unique_pair_Node_ptr_FieldInfo_Lambda_1090, __tree_5517,
    __tree_5517___emplace_unique_a45e_Lambda_1078, __tree_5517___emplace_unique_a45e_Lambda_1090, __tree_60ba,
    __tree_60ba___emplace_unique_f79f_Lambda_1078, __tree_60ba___emplace_unique_f79f_Lambda_1090, __tree_60fd,
    __tree_60fd___emplace_unique_4ba7_Lambda_1078, __tree_60fd___emplace_unique_4ba7_Lambda_1090, __tree_6128,
    __tree_6390, __tree_6390___emplace_unique_04bb_Lambda_1078, __tree_6390___emplace_unique_04bb_Lambda_1090,
    __tree_6390___emplace_unique_7d92_Lambda_1078, __tree_6390___emplace_unique_7d92_Lambda_1090,
    __tree_6390___emplace_unique_pair_const_i32_i32_Lambda_1078,
    __tree_6390___emplace_unique_pair_const_i32_i32_Lambda_1090, __tree_6390___emplace_unique_u32_ref_i32_Lambda_1078,
    __tree_6390___emplace_unique_u32_ref_i32_Lambda_1090, __tree_697a,
    __tree_697a___emplace_unique_Key_ref_bc02_Lambda_1078, __tree_697a___emplace_unique_Key_ref_bc02_Lambda_1090,
    __tree_697a___emplace_unique_Key_ref_nullopt_t_ref_Lambda_1078,
    __tree_697a___emplace_unique_Key_ref_nullopt_t_ref_Lambda_1090, __tree_697a___tree_deleter, __tree_6a1b,
    __tree_6a1b___emplace_unique_a182_Lambda_1078, __tree_6a1b___emplace_unique_a182_Lambda_1090, __tree_6abb,
    __tree_6abb___emplace_unique_MoveKey_ref_i32_Lambda_1078, __tree_6abb___emplace_unique_MoveKey_ref_i32_Lambda_1090,
    __tree_6b46, __tree_6b46___emplace_unique_Node_ptr_ref_2044_Lambda_1078,
    __tree_6b46___emplace_unique_Node_ptr_ref_2044_Lambda_1090,
    __tree_6b46___emplace_unique_Node_ptr_ref_3f03_Lambda_1078,
    __tree_6b46___emplace_unique_Node_ptr_ref_3f03_Lambda_1090, __tree_6cd1,
    __tree_6cd1___emplace_hint_unique_HeapObjectHeader_ptr_ref_Lambda_1109,
    __tree_6cd1___emplace_hint_unique_HeapObjectHeader_ptr_ref_Lambda_1122, __tree_6eee,
    __tree_6eee___emplace_unique_332f_Lambda, __tree_6eee___emplace_unique_fe02_Lambda, __tree_6fc1,
    __tree_6fc1___emplace_unique_pair_string_OrderedStats_Lambda_1078,
    __tree_6fc1___emplace_unique_pair_string_OrderedStats_Lambda_1090, __tree_6fc1___tree_deleter, __tree_72db,
    __tree_72db___emplace_unique_77b6_Lambda_1078, __tree_72db___emplace_unique_77b6_Lambda_1090, __tree_7884,
    __tree_7884___emplace_unique_pair_Zone_ptr_usize_Lambda_1078,
    __tree_7884___emplace_unique_pair_Zone_ptr_usize_Lambda_1090, __tree_7a55,
    __tree_7a55___emplace_unique_e7e0_Lambda_1078, __tree_7a55___emplace_unique_e7e0_Lambda_1090, __tree_7e15,
    __tree_7e15___emplace_unique_c4b2_Lambda_1078, __tree_7e15___emplace_unique_c4b2_Lambda_1090,
    __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_Lambda_1078,
    __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_Lambda_1090,
    __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_ref_Lambda_1078,
    __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_ref_Lambda_1090, __tree_8929,
    __tree_8929___emplace_unique_358e_Lambda_1078, __tree_8929___emplace_unique_358e_Lambda_1090, __tree_8a3e,
    __tree_9077, __tree_9077___copy_construct_tree_Lambda,
    __tree_9077___emplace_unique_pair_const_i8_ptr_const_i8_ptr_Lambda_1078,
    __tree_9077___emplace_unique_pair_const_i8_ptr_const_i8_ptr_Lambda_1090, __tree_9077___tree_deleter, __tree_9bbe,
    __tree_9bbe___emplace_unique_5e26_Lambda_1078, __tree_9bbe___emplace_unique_5e26_Lambda_1090,
    __tree_9bbe___tree_deleter, __tree_9db1, __tree_9fc5, __tree_AddressRegion_e6d1,
    __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_Lambda_1109,
    __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_Lambda_1122,
    __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_ref_Lambda_1109,
    __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_ref_Lambda_1122,
    __tree_Builtin_262a___emplace_unique_Builtin_ref_Lambda_1078,
    __tree_Builtin_262a___emplace_unique_Builtin_ref_Lambda_1090, __tree_Candidate_5708,
    __tree_Candidate_5708___emplace_unique_Candidate_ref_Lambda_1078,
    __tree_Candidate_5708___emplace_unique_Candidate_ref_Lambda_1090,
    __tree_ElementsKind_2161___emplace_unique_ElementsKind_Lambda_1078,
    __tree_ElementsKind_2161___emplace_unique_ElementsKind_Lambda_1090,
    __tree_ElementsKind_2161___insert_range_unique_fe66_Lambda_1186,
    __tree_ElementsKind_2161___insert_range_unique_fe66_Lambda_1202, __tree_Impl_ptr_1fa0,
    __tree_Impl_ptr_1fa0___emplace_unique_Impl_ptr_ref_Lambda_1078,
    __tree_Impl_ptr_1fa0___emplace_unique_Impl_ptr_ref_Lambda_1090, __tree_LiveRange_ptr_48db, __tree_Node_ptr_f7d2,
    __tree_OpIndex_3013, __tree_OpIndex_3013___emplace_unique_OpIndex_ref_Lambda_1078,
    __tree_OpIndex_3013___emplace_unique_OpIndex_ref_Lambda_1090, __tree_PropertyKey_fe47,
    __tree_PropertyKey_fe47___emplace_unique_PropertyKey_Lambda_1078,
    __tree_PropertyKey_fe47___emplace_unique_PropertyKey_Lambda_1090,
    __tree_PropertyKey_fe47___emplace_unique_PropertyKey_ref_Lambda_1078,
    __tree_PropertyKey_fe47___emplace_unique_PropertyKey_ref_Lambda_1090,
    __tree_PropertyKey_fe47___insert_range_unique_a88f_Lambda_1186,
    __tree_PropertyKey_fe47___insert_range_unique_a88f_Lambda_1202, __tree_RpoNumber_b1c7,
    __tree_RpoNumber_b1c7___emplace_unique_RpoNumber_ref_Lambda_1078,
    __tree_RpoNumber_b1c7___emplace_unique_RpoNumber_ref_Lambda_1090, __tree_RpoNumber_ec60,
    __tree_RpoNumber_ec60___emplace_unique_RpoNumber_Lambda_1078,
    __tree_RpoNumber_ec60___emplace_unique_RpoNumber_Lambda_1090, __tree_Segment_7d6c, __tree_String16_f71d,
    __tree_String16_f71d___emplace_hint_unique_String16_ref_Lambda_1109,
    __tree_String16_f71d___emplace_hint_unique_String16_ref_Lambda_1122, __tree_String16_f71d___tree_deleter,
    __tree_ValueNode_ptr_6a81, __tree_ValueNode_ptr_6a81___emplace_unique_ValueNode_ptr_Lambda_1078,
    __tree_ValueNode_ptr_6a81___emplace_unique_ValueNode_ptr_Lambda_1090, __tree_WeakCallbackItem_8269,
    __tree_WeakCallbackItem_8269___emplace_unique_WeakCallbackItem_ref_Lambda_1078,
    __tree_WeakCallbackItem_8269___emplace_unique_WeakCallbackItem_ref_Lambda_1090, __tree_a276,
    __tree_a276___emplace_unique_76fe_Lambda_1078, __tree_a276___emplace_unique_76fe_Lambda_1090, __tree_a684,
    __tree_a684___emplace_unique_e5ae_Lambda_1078, __tree_a684___emplace_unique_e5ae_Lambda_1090,
    __tree_a684___emplace_unique_u32_ref_bool_ref_Lambda_1078,
    __tree_a684___emplace_unique_u32_ref_bool_ref_Lambda_1090, __tree_a883,
    __tree_a883___emplace_unique_pair_const_usize_WasmCodePointer_Lambda_1078,
    __tree_a883___emplace_unique_pair_const_usize_WasmCodePointer_Lambda_1090, __tree_a94c,
    __tree_a94c___emplace_unique_73f9_Lambda_1078, __tree_a94c___emplace_unique_73f9_Lambda_1090, __tree_a958,
    __tree_a958___emplace_unique_a4cb_Lambda_1078, __tree_a958___emplace_unique_a4cb_Lambda_1090,
    __tree_a958___tree_deleter, __tree_a9e4, __tree_a9e4___emplace_unique_b5b3_Lambda_1078,
    __tree_a9e4___emplace_unique_b5b3_Lambda_1090, __tree_a9f2, __tree_a9f2___emplace_unique_989c_Lambda_1078,
    __tree_a9f2___emplace_unique_989c_Lambda_1090, __tree_abb5, __tree_abb5___tree_deleter, __tree_af6c, __tree_b11a,
    __tree_b11a___emplace_unique_1803_Lambda_1078, __tree_b11a___emplace_unique_1803_Lambda_1090,
    __tree_b11a___emplace_unique_9e2a_Lambda_1078, __tree_b11a___emplace_unique_9e2a_Lambda_1090, __tree_b4ae,
    __tree_b4ae___emplace_unique_9a3a_Lambda_1078, __tree_b4ae___emplace_unique_9a3a_Lambda_1090, __tree_b5e7,
    __tree_b5e7___emplace_unique_248c_Lambda_1078, __tree_b5e7___emplace_unique_248c_Lambda_1090, __tree_b65c,
    __tree_b65c___tree_deleter, __tree_bd99, __tree_bd99___emplace_unique_pair_const_i32_BasicBlock_ptr_Lambda_1078,
    __tree_bd99___emplace_unique_pair_const_i32_BasicBlock_ptr_Lambda_1090, __tree_c0e8,
    __tree_c0e8___emplace_unique_2b65_Lambda_1078, __tree_c0e8___emplace_unique_2b65_Lambda_1090,
    __tree_c0e8___emplace_unique_859f_Lambda_1078, __tree_c0e8___emplace_unique_859f_Lambda_1090,
    __tree_c0e8___tree_deleter, __tree_c15b, __tree_c15b___emplace_unique_1945_Lambda_1078,
    __tree_c15b___emplace_unique_1945_Lambda_1090, __tree_c4d6,
    __tree_c4d6___emplace_unique_pair_u32_NameMap_Lambda_1078,
    __tree_c4d6___emplace_unique_pair_u32_NameMap_Lambda_1090, __tree_c4d6___tree_deleter, __tree_c6c1,
    __tree_c6c1___emplace_unique_StoreLoadInfo_StoreOp_ref_Lambda_1078,
    __tree_c6c1___emplace_unique_StoreLoadInfo_StoreOp_ref_Lambda_1090, __tree_c9f0,
    __tree_c9f0___emplace_unique_6016_Lambda_1078, __tree_c9f0___emplace_unique_6016_Lambda_1090,
    __tree_c9f0___emplace_unique_6b7a_Lambda_1078, __tree_c9f0___emplace_unique_6b7a_Lambda_1090, __tree_ca2a,
    __tree_ca2a___emplace_hint_unique_usize_ref_JitAllocation_ref_Lambda_1109,
    __tree_ca2a___emplace_hint_unique_usize_ref_JitAllocation_ref_Lambda_1122,
    __tree_ca2a___emplace_unique_usize_ref_JitAllocation_Lambda_1078,
    __tree_ca2a___emplace_unique_usize_ref_JitAllocation_Lambda_1090,
    __tree_ca2a___insert_range_unique_192b_Lambda_1186, __tree_ca2a___insert_range_unique_192b_Lambda_1202,
    __tree_cc9d, __tree_cc9d___emplace_unique_u8_ref_i32_Lambda_1078,
    __tree_cc9d___emplace_unique_u8_ref_i32_Lambda_1090, __tree_cf6a, __tree_cf6a___emplace_unique_8064_Lambda_1078,
    __tree_cf6a___emplace_unique_8064_Lambda_1090, __tree_const_Block_ptr_46e2,
    __tree_const_Block_ptr_46e2___emplace_unique_Block_ptr_ref_Lambda_1078,
    __tree_const_Block_ptr_46e2___emplace_unique_Block_ptr_ref_Lambda_1090, __tree_const_iterator_03b5,
    __tree_const_iterator_055c, __tree_const_iterator_0942, __tree_const_iterator_0dae, __tree_const_iterator_127a,
    __tree_const_iterator_1f29, __tree_const_iterator_238d, __tree_const_iterator_3291, __tree_const_iterator_357b,
    __tree_const_iterator_39c5, __tree_const_iterator_4e56, __tree_const_iterator_5034, __tree_const_iterator_5899,
    __tree_const_iterator_58f6, __tree_const_iterator_593e, __tree_const_iterator_5a0c, __tree_const_iterator_5da7,
    __tree_const_iterator_63ed, __tree_const_iterator_6421, __tree_const_iterator_6c4e, __tree_const_iterator_6d97,
    __tree_const_iterator_7d5c, __tree_const_iterator_7fff, __tree_const_iterator_81d0, __tree_const_iterator_85c9,
    __tree_const_iterator_8717, __tree_const_iterator_9905, __tree_const_iterator_AddressRegion_518b,
    __tree_const_iterator_Impl_ptr_eb42, __tree_const_iterator_LiveRange_ptr_e887, __tree_const_iterator_OpIndex_202a,
    __tree_const_iterator_PropertyKey_d7fb, __tree_const_iterator_RpoNumber_8633, __tree_const_iterator_String16_d93e,
    __tree_const_iterator_a023, __tree_const_iterator_a3c3, __tree_const_iterator_ad51, __tree_const_iterator_b3e7,
    __tree_const_iterator_b46a, __tree_const_iterator_b8db, __tree_const_iterator_bc52, __tree_const_iterator_d3cd,
    __tree_const_iterator_dbcb, __tree_const_iterator_f790, __tree_const_iterator_feec,
    __tree_const_iterator_string_3d7e, __tree_const_iterator_u16_c121, __tree_d3a3,
    __tree_d3a3___emplace_unique_676c_Lambda_1078, __tree_d3a3___emplace_unique_676c_Lambda_1090,
    __tree_d3a3___tree_deleter, __tree_d3a8, __tree_d3a8___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __tree_d3a8___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __tree_d3a8___insert_range_unique_cb77_Lambda_1186, __tree_d3a8___insert_range_unique_cb77_Lambda_1202,
    __tree_d40f, __tree_d40f___tree_deleter, __tree_d41f,
    __tree_d41f___emplace_unique_pair_string_PhaseStats_Lambda_1078,
    __tree_d41f___emplace_unique_pair_string_PhaseStats_Lambda_1090, __tree_d41f___tree_deleter, __tree_d519,
    __tree_d519___emplace_unique_isize_ref_IntPtrConstant_ptr_ref_Lambda_1078,
    __tree_d519___emplace_unique_isize_ref_IntPtrConstant_ptr_ref_Lambda_1090, __tree_d801,
    __tree_d801___emplace_unique_10c2_Lambda_1078, __tree_d801___emplace_unique_10c2_Lambda_1090, __tree_d895,
    __tree_d895___emplace_unique_5db1_Lambda_1078, __tree_d895___emplace_unique_5db1_Lambda_1090, __tree_dd07,
    __tree_dd07___emplace_unique_4c3b_Lambda_1078, __tree_dd07___emplace_unique_4c3b_Lambda_1090,
    __tree_dd07___emplace_unique_97df_Lambda_1078, __tree_dd07___emplace_unique_97df_Lambda_1090, __tree_dd37,
    __tree_dd37___emplace_unique_void_ptr_ptr_ref_mutrtcvoid_Lambda_1078,
    __tree_dd37___emplace_unique_void_ptr_ptr_ref_mutrtcvoid_Lambda_1090, __tree_e066,
    __tree_e066___emplace_unique_7308_Lambda_1078, __tree_e066___emplace_unique_7308_Lambda_1090, __tree_e08b,
    __tree_e08b___emplace_unique_f21e_Lambda_1078, __tree_e08b___emplace_unique_f21e_Lambda_1090,
    __tree_e08b___tree_deleter, __tree_e423, __tree_e423___emplace_unique_i32_ref_28a3_Lambda_1078,
    __tree_e423___emplace_unique_i32_ref_28a3_Lambda_1090, __tree_e423___emplace_unique_i32_ref_395c_Lambda_1078,
    __tree_e423___emplace_unique_i32_ref_395c_Lambda_1090, __tree_e626, __tree_e626___emplace_unique_7764_Lambda_1078,
    __tree_e626___emplace_unique_7764_Lambda_1090, __tree_e684,
    __tree_e684___emplace_unique_usize_ref_usize_ref_Lambda_1078,
    __tree_e684___emplace_unique_usize_ref_usize_ref_Lambda_1090, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_f258, __tree_f258___emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref_Lambda_1078,
    __tree_f258___emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref_Lambda_1090, __tree_f2f9,
    __tree_f2f9___emplace_hint_unique_usize_WasmCode_ptr_ref_Lambda_1109,
    __tree_f2f9___emplace_hint_unique_usize_WasmCode_ptr_ref_Lambda_1122, __tree_f569,
    __tree_f569___emplace_unique_const_MemoryChunk_ptr_Lambda_1078,
    __tree_f569___emplace_unique_const_MemoryChunk_ptr_Lambda_1090, __tree_f63c,
    __tree_f63c___emplace_unique_9fd9_Lambda_1078, __tree_f63c___emplace_unique_9fd9_Lambda_1090, __tree_f9f2,
    __tree_f9f2___emplace_unique_u32_ref_Uint32Constant_ptr_ref_Lambda_1078,
    __tree_f9f2___emplace_unique_u32_ref_Uint32Constant_ptr_ref_Lambda_1090, __tree_f9ff, __tree_fa61,
    __tree_fa61___emplace_unique_pair_i32_PhiMapValue_ptr_Lambda_1078,
    __tree_fa61___emplace_unique_pair_i32_PhiMapValue_ptr_Lambda_1090, __tree_ffef,
    __tree_i32_less_i32_ZoneIntAllocator, __tree_i32_less_i32_ZoneIntAllocator___emplace_unique_i32_ref_Lambda_1078,
    __tree_i32_less_i32_ZoneIntAllocator___emplace_unique_i32_ref_Lambda_1090, __tree_i32_less_i32_allocator_i32,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_ref_Lambda_1078,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_ref_Lambda_1090, __tree_iterator_026f, __tree_iterator_02cb,
    __tree_iterator_0811, __tree_iterator_0941, __tree_iterator_0d40, __tree_iterator_0e90, __tree_iterator_145d,
    __tree_iterator_178d, __tree_iterator_1ac4, __tree_iterator_1e46, __tree_iterator_2192, __tree_iterator_21be,
    __tree_iterator_2329, __tree_iterator_232b, __tree_iterator_26cf, __tree_iterator_2812, __tree_iterator_2e03,
    __tree_iterator_2f82, __tree_iterator_3062, __tree_iterator_3734, __tree_iterator_398c, __tree_iterator_3d01,
    __tree_iterator_3dda, __tree_iterator_401f, __tree_iterator_41b7, __tree_iterator_423b, __tree_iterator_432a,
    __tree_iterator_470e, __tree_iterator_48e7, __tree_iterator_4a4b, __tree_iterator_4a96, __tree_iterator_4bc5,
    __tree_iterator_50e4, __tree_iterator_5588, __tree_iterator_5a2f, __tree_iterator_5bfd, __tree_iterator_5d4c,
    __tree_iterator_5dd4, __tree_iterator_6757, __tree_iterator_6932, __tree_iterator_6baa, __tree_iterator_6e90,
    __tree_iterator_6f39, __tree_iterator_730f, __tree_iterator_7e95, __tree_iterator_7fcd, __tree_iterator_8364,
    __tree_iterator_846b, __tree_iterator_85ef, __tree_iterator_8a06, __tree_iterator_8c32, __tree_iterator_8dfa,
    __tree_iterator_8fad, __tree_iterator_9011, __tree_iterator_914e, __tree_iterator_9571, __tree_iterator_96fd,
    __tree_iterator_9e58, __tree_iterator_AddressRegion_88b2, __tree_iterator_Candidate_b7bf,
    __tree_iterator_Impl_ptr_3381, __tree_iterator_LiveRange_ptr_a8b0, __tree_iterator_Node_ptr_1473,
    __tree_iterator_OpIndex_7dd7, __tree_iterator_PropertyKey_d74c, __tree_iterator_RpoNumber_347c,
    __tree_iterator_Segment_0c0b, __tree_iterator_String16_7ea0, __tree_iterator_ValueNode_ptr_d29b,
    __tree_iterator_WeakCallbackItem_d9f6, __tree_iterator_a2d3, __tree_iterator_a2d6, __tree_iterator_a6cd,
    __tree_iterator_a7fc, __tree_iterator_a99e, __tree_iterator_acd4, __tree_iterator_af2b, __tree_iterator_af71,
    __tree_iterator_ba7b, __tree_iterator_bb2d, __tree_iterator_be99, __tree_iterator_c11e, __tree_iterator_c9f6,
    __tree_iterator_ce59, __tree_iterator_cf3d, __tree_iterator_cf5f, __tree_iterator_const_Block_ptr_731e,
    __tree_iterator_d127, __tree_iterator_d174, __tree_iterator_d237, __tree_iterator_d4f2, __tree_iterator_d627,
    __tree_iterator_d8a4, __tree_iterator_d90d, __tree_iterator_db61, __tree_iterator_e025, __tree_iterator_e782,
    __tree_iterator_e799, __tree_iterator_e836, __tree_iterator_e942, __tree_iterator_e97e, __tree_iterator_e9f8,
    __tree_iterator_f0f7, __tree_iterator_f3ff, __tree_iterator_f7aa, __tree_iterator_f943, __tree_iterator_fd13,
    __tree_iterator_ff84, __tree_iterator_i32_4dcd, __tree_iterator_string_d3f1, __tree_iterator_u16_be7a,
    __tree_iterator_u32_7c70, __tree_iterator_u8_07f8, __tree_iterator_usize_c8e3, __tree_iterator_void_ptr_6bf1,
    __tree_max, __tree_min, __tree_node_0184, __tree_node_05fb, __tree_node_084e, __tree_node_0f1e, __tree_node_1ad7,
    __tree_node_1af7, __tree_node_2b94, __tree_node_3004, __tree_node_3428, __tree_node_36ca, __tree_node_3baf,
    __tree_node_3bdf, __tree_node_3e1f, __tree_node_43a7, __tree_node_44d3, __tree_node_48d6, __tree_node_4a0d,
    __tree_node_4ae9, __tree_node_53ab, __tree_node_5714, __tree_node_5e68, __tree_node_651f, __tree_node_66eb,
    __tree_node_732c, __tree_node_73e4, __tree_node_73f1, __tree_node_77c2, __tree_node_817c, __tree_node_84b9,
    __tree_node_8e5b, __tree_node_93b1, __tree_node_954c, __tree_node_97ae, __tree_node_97bc, __tree_node_9c0f,
    __tree_node_9f1a, __tree_node_Handle_SourceTextModule_void_ptr, __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    __tree_node_Tagged_AccessorPair_void_ptr, __tree_node___value_type_f64_u32_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_u32_bool_void_ptr,
    __tree_node___value_type_u32_u32_void_ptr, __tree_node___value_type_u8_u8_void_ptr,
    __tree_node___value_type_usize_i32_void_ptr, __tree_node___value_type_usize_u32_void_ptr, __tree_node_a021,
    __tree_node_a337, __tree_node_a66a, __tree_node_adf4, __tree_node_b09d, __tree_node_b1f7, __tree_node_b2bc,
    __tree_node_b6a4, __tree_node_ba8e, __tree_node_base_void_ptr, __tree_node_bc6c, __tree_node_bd7b,
    __tree_node_c255, __tree_node_c9a1, __tree_node_cc8f, __tree_node_d314, __tree_node_d317, __tree_node_d3eb,
    __tree_node_destructor, __tree_node_e1ab, __tree_node_e851, __tree_node_ebeb, __tree_node_f711, __tree_node_f713,
    __tree_node_f73a, __tree_node_string_view_void_ptr, __tree_node_string_void_ptr, __tree_string_f36e,
    __tree_string_f36e___emplace_unique_string_Lambda_1078, __tree_string_f36e___emplace_unique_string_Lambda_1090,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1078,
    __tree_string_f36e___emplace_unique_string_ref_Lambda_1090,
    __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda,
    __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda, __tree_string_view_1a31,
    __tree_string_view_1a31___insert_range_unique_6427_Lambda_1186,
    __tree_string_view_1a31___insert_range_unique_6427_Lambda_1202, __tree_u16_less_u16_allocator_u16,
    __tree_u16_less_u16_allocator_u16___copy_construct_tree_Lambda,
    __tree_u16_less_u16_allocator_u16___insert_range_unique_const_u16_ptr_const_u16_ptr_Lambda_1186,
    __tree_u16_less_u16_allocator_u16___insert_range_unique_const_u16_ptr_const_u16_ptr_Lambda_1202,
    __tree_u16_less_u16_allocator_u16___tree_deleter, __tree_u32_less_u32_ZoneAllocator_u32,
    __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_Lambda_1078,
    __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_Lambda_1090,
    __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_ref_Lambda_1078,
    __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_ref_Lambda_1090, __tree_u32_less_u32_allocator_u32,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_ref_Lambda_1078,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_ref_Lambda_1090, __tree_u8_less_u8_allocator_u8,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090, __tree_usize_less_usize_allocator_usize,
    __tree_usize_less_usize_allocator_usize___copy_construct_tree_Lambda,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_ref_Lambda_1078,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_ref_Lambda_1090,
    __tree_usize_less_usize_allocator_usize___tree_deleter, __tree_void_ptr_60f7,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::make_transparent::{__Cr___as_transparent_T_47_66c33, __Cr___as_transparent_T_47_711c7};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_e8545, __lazy_compare_result, __lazy_compare_result_0b56,
    __lazy_compare_result_16d7, __lazy_compare_result_515e, __lazy_compare_result_7659, __lazy_compare_result_8fee,
    __lazy_compare_result_StoreInfoCompare_604e, __lazy_compare_result_less_Builtin_Builtin_Builtin,
    __lazy_compare_result_less_Key_Key_Key, __lazy_compare_result_less_OpIndex_OpIndex_OpIndex,
    __lazy_compare_result_less_e85a, __lazy_compare_result_less_void_ptr_void_ptr_void_ptr,
    __lazy_synth_three_way_comparator_5f01, __lazy_synth_three_way_comparator_9d4a,
    __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1, __lazy_synth_three_way_comparator_less_3206,
    __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin,
    __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex,
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string, __lazy_synth_three_way_comparator_less_f28c,
    __lazy_synth_three_way_comparator_less_i32_i32, __lazy_synth_three_way_comparator_less_i32_i32_i32,
    __lazy_synth_three_way_comparator_less_string_string_string,
    __lazy_synth_three_way_comparator_less_string_view_d620,
    __lazy_synth_three_way_comparator_less_string_view_string_view, __lazy_synth_three_way_comparator_less_u16_u16_u16,
    __lazy_synth_three_way_comparator_less_u32_u32, __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_6a94, pair_Isolate_ptr_3e0a,
    pair_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_b17a, pair_const_MapRef_ZoneVector_MapRef,
    pair_const_Node_ptr_e8ba, pair_const_Vector_const_u32_Tree_ptr, pair_const_i32_Handle_Script, pair_const_i32_cecd,
    pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32, pair_const_pair_isize_isize_i32,
    pair_const_pair_usize_usize_bool, pair_const_pair_usize_usize_u32, pair_const_string_MeasureUnit,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_const_string,
    pair_const_string_d470, pair_const_string_efc8, pair_const_string_pair_usize_usize,
    pair_const_string_unique_ptr_Calendar, pair_const_string_usize, pair_const_u32_4915, pair_const_u32_NameMap,
    pair_const_u32_e47d, pair_const_u32_string, pair_const_usize_0dee, pair_e2bc, pair_fa6c,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::{__Cr_swap_T_T_41_33367, __Cr_swap_T_T_41_4e003};
use crate::lib::__vector::vector::vector_i32;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603,
    __lazy_synth_three_way_comparator_1817, __lazy_synth_three_way_comparator_1b5d,
    __lazy_synth_three_way_comparator_2148, __lazy_synth_three_way_comparator_2433,
    __lazy_synth_three_way_comparator_284b, __lazy_synth_three_way_comparator_3676,
    __lazy_synth_three_way_comparator_38a7, __lazy_synth_three_way_comparator_40e8,
    __lazy_synth_three_way_comparator_419a, __lazy_synth_three_way_comparator_44c5,
    __lazy_synth_three_way_comparator_47cc, __lazy_synth_three_way_comparator_4840,
    __lazy_synth_three_way_comparator_5d92, __lazy_synth_three_way_comparator_5f6a,
    __lazy_synth_three_way_comparator_70f1, __lazy_synth_three_way_comparator_785c,
    __lazy_synth_three_way_comparator_78ea, __lazy_synth_three_way_comparator_7b82,
    __lazy_synth_three_way_comparator_7e2b, __lazy_synth_three_way_comparator_7e64,
    __lazy_synth_three_way_comparator_8186, __lazy_synth_three_way_comparator_95cb,
    __lazy_synth_three_way_comparator_972b, __lazy_synth_three_way_comparator_9ef6,
    __lazy_synth_three_way_comparator_a615, __lazy_synth_three_way_comparator_aca2,
    __lazy_synth_three_way_comparator_c61e, __lazy_synth_three_way_comparator_ca20,
    __lazy_synth_three_way_comparator_d2a2, __lazy_synth_three_way_comparator_e446,
    __lazy_synth_three_way_comparator_eeff, __lazy_synth_three_way_comparator_fdb8, __map_const_iterator,
    __map_iterator, __map_value_compare_c6e9, __map_value_compare_string_a718, __map_value_compare_u32_731c,
    __map_value_compare_u32_88bb, __map_value_compare_usize_e9ea,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_pair_usize_usize_ref_ad768, __Cr_tuple_pair_usize_usize_ref_de7e6,
    tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32, tuple_pair_i32_String16_ref,
};
use crate::opaque::{
    __value_type, __value_type_5775, __value_type_9c3c, __value_type_Capture_ptr_ZoneList_i32_ptr,
    __value_type_Isolate_ptr_b0c6, __value_type_MapRef_ZoneVector_MapRef, __value_type_Node_ptr_1ca8,
    __value_type_Node_ptr_ZoneCompactSet_MapRef, __value_type_Node_ptr_ZoneVector_Node_ptr,
    __value_type_Vector_const_u32_Tree_ptr, __value_type_const_string_MeasureUnit,
    __value_type_const_string_const_string, __value_type_i32_216e, __value_type_i32_Handle_Script,
    __value_type_pair_i32_String16_f64, __value_type_pair_i32_String16_i32, __value_type_pair_isize_isize_i32,
    __value_type_pair_usize_usize_bool, __value_type_pair_usize_usize_u32, __value_type_string_43e6,
    __value_type_string_800c, __value_type_string_OrderedStats, __value_type_string_PhaseStats,
    __value_type_string_pair_usize_usize, __value_type_string_unique_ptr_Calendar, __value_type_string_usize,
    __value_type_u32_NameMap, __value_type_u32_Vector_InliningTree_ptr, __value_type_u32_f1ab, __value_type_u32_string,
    __value_type_usize_f017,
};
use crate::src::ast::ast::{Block, JumpStatement, Suspend, SwitchStatement, Throw};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_ModuleRequestComparer,
};
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::label::Label;
use crate::src::common::code_memory_access::{
    ThreadIsolation_JitAllocation, ThreadIsolation_JitPage, ThreadIsolation_StlAllocator,
    ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove, RpoNumber};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, LinearScanAllocator_UnhandledLiveRangeOrdering,
    LiveRange, RegisterAllocationData_PhiMapValue, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_0089, __construct_at_0762, __construct_at_07ae, __construct_at_0a73, __construct_at_1665,
    __construct_at_1f46, __construct_at_286f, __construct_at_2886, __construct_at_2915, __construct_at_315c,
    __construct_at_3263, __construct_at_39c2, __construct_at_3de2, __construct_at_44be, __construct_at_4866,
    __construct_at_4b19, __construct_at_4b92, __construct_at_5518, __construct_at_5809, __construct_at_5980,
    __construct_at_5fda, __construct_at_6040, __construct_at_65d8, __construct_at_66f3, __construct_at_6783,
    __construct_at_6807, __construct_at_6efc, __construct_at_7343, __construct_at_7a45, __construct_at_7f24,
    __construct_at_891a, __construct_at_8bce, __construct_at_8ed2, __construct_at_8f39, __construct_at_9085,
    __construct_at_9257, __construct_at_a08f, __construct_at_a913, __construct_at_aaf1, __construct_at_b30d,
    __construct_at_b853, __construct_at_c4eb, __construct_at_c69a, __construct_at_caeb, __construct_at_cd8c,
    __construct_at_d230, __construct_at_d2cd, __construct_at_de99, __construct_at_df40, __construct_at_e647,
    __construct_at_fb86, __construct_at_fdf0, __construct_at_ff56,
};
use crate::src::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_93970,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_ecd18,
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_18099,
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_5d250,
    __Cr___try_key_extraction_u32_Lambda_Lambda_u32_ref_Lambda_Lambda_u32_ref_106_04386,
    __Cr___try_key_extraction_u32_Lambda_Lambda_u32_ref_Lambda_Lambda_u32_ref_106_cc459, __try_key_extraction_39ba,
    __try_key_extraction_3bc1, __try_key_extraction_48a3, __try_key_extraction_502d, __try_key_extraction_7189,
    __try_key_extraction_8585, __try_key_extraction_89f7, __try_key_extraction_94f0, __try_key_extraction_9728,
    __try_key_extraction_AddressRegion_992a, __try_key_extraction_AddressRegion_f047,
    __try_key_extraction_BasicBlock_ptr_f903, __try_key_extraction_Builtin_Lambda_86dd,
    __try_key_extraction_Candidate_Lambda_ee12, __try_key_extraction_ElementsKind_a866,
    __try_key_extraction_ElementsKind_a927, __try_key_extraction_ElementsKind_ccf8,
    __try_key_extraction_Impl_ptr_Lambda_1c19, __try_key_extraction_Impl_ptr_Lambda_3326,
    __try_key_extraction_Impl_ptr_Lambda_672b, __try_key_extraction_Isolate_ptr_0635,
    __try_key_extraction_Isolate_ptr_a92c, __try_key_extraction_Isolate_ptr_f108, __try_key_extraction_Key_Lambda_5d50,
    __try_key_extraction_Key_Lambda_8041, __try_key_extraction_Label_ptr_Lambda_3318,
    __try_key_extraction_MapRef_Lambda_79cb, __try_key_extraction_MoveKey_Lambda_9353,
    __try_key_extraction_MoveKey_Lambda_af62, __try_key_extraction_Node_ptr_Lambda_2b3f,
    __try_key_extraction_Node_ptr_Lambda_2d28, __try_key_extraction_Node_ptr_Lambda_3607,
    __try_key_extraction_Node_ptr_Lambda_4317, __try_key_extraction_Node_ptr_Lambda_b402,
    __try_key_extraction_Node_ptr_Lambda_ebda, __try_key_extraction_Node_ptr_Lambda_f032,
    __try_key_extraction_OpIndex_Lambda_28d8, __try_key_extraction_OpIndex_Lambda_364a,
    __try_key_extraction_OpIndex_Lambda_5e44, __try_key_extraction_OpIndex_Lambda_8f83,
    __try_key_extraction_OpIndex_Lambda_93a9, __try_key_extraction_OpIndex_Lambda_9d54,
    __try_key_extraction_OpIndex_Lambda_c6b8, __try_key_extraction_PropertyKey_3154,
    __try_key_extraction_PropertyKey_8a3a, __try_key_extraction_PropertyKey_e36b,
    __try_key_extraction_RootIndex_Lambda_7ba2, __try_key_extraction_RpoNumber_Lambda_8656,
    __try_key_extraction_RpoNumber_Lambda_9d64, __try_key_extraction_RpoNumber_Lambda_d8eb,
    __try_key_extraction_String16_Lambda_1c48, __try_key_extraction_String16_Lambda_6f2b,
    __try_key_extraction_String16_Lambda_ba58, __try_key_extraction_String16_Lambda_e45f,
    __try_key_extraction_Tagged_Smi_64d2, __try_key_extraction_Tagged_Smi_ba8a,
    __try_key_extraction_ValueNode_ptr_4e9e, __try_key_extraction_ValueNode_ptr_e2f8,
    __try_key_extraction_Variable_Lambda_0328, __try_key_extraction_Variable_Lambda_77ed,
    __try_key_extraction_Vector_const_u32_65cc, __try_key_extraction_WeakCallbackItem_a159,
    __try_key_extraction_ZoneObject_ptr_00c9, __try_key_extraction_ZoneObject_ptr_7fe5,
    __try_key_extraction_ZoneObject_ptr_807b, __try_key_extraction_ZoneObject_ptr_9ae6,
    __try_key_extraction_ZoneObject_ptr_d3ab, __try_key_extraction_Zone_ptr_Lambda_7950, __try_key_extraction_ab72,
    __try_key_extraction_addf, __try_key_extraction_b129, __try_key_extraction_b333, __try_key_extraction_b359,
    __try_key_extraction_b5c3, __try_key_extraction_b96c, __try_key_extraction_b998, __try_key_extraction_ba97,
    __try_key_extraction_const_Block_ptr_4f08, __try_key_extraction_const_string_66a2,
    __try_key_extraction_const_string_8964, __try_key_extraction_const_u8_ptr_5219, __try_key_extraction_d147,
    __try_key_extraction_e15b, __try_key_extraction_ea98, __try_key_extraction_ec1a, __try_key_extraction_f40a,
    __try_key_extraction_f54d, __try_key_extraction_f64_Lambda_0f1d, __try_key_extraction_fbfd,
    __try_key_extraction_i32_Lambda_000d, __try_key_extraction_i32_Lambda_074d, __try_key_extraction_i32_Lambda_0d3e,
    __try_key_extraction_i32_Lambda_191d, __try_key_extraction_i32_Lambda_2648, __try_key_extraction_i32_Lambda_2e41,
    __try_key_extraction_i32_Lambda_2f88, __try_key_extraction_i32_Lambda_31bd, __try_key_extraction_i32_Lambda_3f6c,
    __try_key_extraction_i32_Lambda_749f, __try_key_extraction_i32_Lambda_787e, __try_key_extraction_i32_Lambda_822b,
    __try_key_extraction_i32_Lambda_Lambda_u32_ref_i32, __try_key_extraction_i32_Lambda_a030,
    __try_key_extraction_i32_Lambda_b571, __try_key_extraction_i32_Lambda_ca67, __try_key_extraction_i32_Lambda_d44f,
    __try_key_extraction_i32_Lambda_ec6b, __try_key_extraction_isize_Lambda_3b4d,
    __try_key_extraction_isize_Lambda_411a, __try_key_extraction_pair_isize_isize_c1db,
    __try_key_extraction_pair_usize_usize_a610, __try_key_extraction_pair_usize_usize_e1fb,
    __try_key_extraction_string_Lambda_9445, __try_key_extraction_string_Lambda_9668,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_string_Lambda_a5df,
    __try_key_extraction_string_Lambda_ac15, __try_key_extraction_string_Lambda_f5d0,
    __try_key_extraction_string_Lambda_f81e, __try_key_extraction_string_view_7b80,
    __try_key_extraction_u16_Lambda_Lambda_u16_ref, __try_key_extraction_u32_Lambda_1b4b,
    __try_key_extraction_u32_Lambda_2aa4, __try_key_extraction_u32_Lambda_3b31, __try_key_extraction_u32_Lambda_50fa,
    __try_key_extraction_u32_Lambda_6506, __try_key_extraction_u32_Lambda_6bed, __try_key_extraction_u32_Lambda_7cbc,
    __try_key_extraction_u32_Lambda_982a, __try_key_extraction_u32_Lambda_Lambda_u32,
    __try_key_extraction_u32_Lambda_ac92, __try_key_extraction_u32_Lambda_b896, __try_key_extraction_u32_Lambda_c351,
    __try_key_extraction_u32_Lambda_c6d8, __try_key_extraction_u32_Lambda_f428,
    __try_key_extraction_u8_Lambda_Lambda_u8_ref_i32, __try_key_extraction_usize_Lambda_1634,
    __try_key_extraction_usize_Lambda_4d7d, __try_key_extraction_usize_Lambda_5478,
    __try_key_extraction_usize_Lambda_5b84, __try_key_extraction_usize_Lambda_9615,
    __try_key_extraction_usize_Lambda_9a20, __try_key_extraction_usize_Lambda_Lambda_usize_ref,
    __try_key_extraction_usize_Lambda_a93d, __try_key_extraction_usize_Lambda_b1a3,
    __try_key_extraction_usize_Lambda_d000, __try_key_extraction_usize_Lambda_ef6a,
    __try_key_extraction_usize_Lambda_f307, __try_key_extraction_void_ptr_ptr_313e,
};
use crate::src::handles::handles::Handle;
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::injected_script::InjectedScript_ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyCollectorImpl, V8DebuggerAgentImpl_BreakpointInfo};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{
    InlinedAllocation, IntPtrConstant, PropertyKey, RootConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_Smi, internal_Tagged_c3d49};
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::profiler::allocation_tracker::AddressToTraceMap_RangeStack;
use crate::src::profiler::profile_generator::InstructionStreamMap_CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocator_2b9a, ZoneAllocator_7cd5, ZoneAllocator_92ec};
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;

impl __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    #[inline]
    pub unsafe fn ctor_d72f(this: *mut Self, __na: allocator_37d1, __args: *mut pair<*const i8, *const i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_87f5(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_bda3(this: *mut Self, __na: allocator_37d1, __args: *mut pair_const_string_const_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_926c(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_b457(this: *mut Self, __na: allocator_37d1, __args: *mut pair_const_string_const_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_90c8(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit> {
    #[inline]
    pub unsafe fn ctor_2466(
        this: *mut Self,
        __na: allocator_dbf3,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_dbf3>::construct_f547(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_b1f7 {
    #[inline]
    pub unsafe fn ctor_6420(this: *mut Self, __na: allocator<Self>, __args: *mut u8, __args_3: *mut PageMemoryRegion) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_T_T_361_fe031::<u8, PageMemoryRegion>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node_a66a {
    #[inline]
    pub unsafe fn ctor_2307(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut *const rt::c_void,
        __args_3: *mut *mut rt::c_void,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_T_T_T_mutrtcvoid_ref_361::<allocator<Self>, *const rt::c_void, u8>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node_53ab {
    #[inline]
    pub unsafe fn ctor_c1c4(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: i32,
        __args_3: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_6277(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_cc8f {
    #[inline]
    pub unsafe fn ctor_5611(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_bbb3(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_0153(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_5e231::<
            allocator<Self>,
            i32,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_50d1(this: *mut Self, __na: *mut ZoneAllocator<Self>, __args: u32, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_pair_const_i32_i32_u32_ref_i32_0(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node_84b9 {
    #[inline]
    pub unsafe fn ctor_3615(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_e613(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script> {
    #[inline]
    pub unsafe fn ctor_7260(
        this: *mut Self,
        __na: allocator_e916,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e916>::construct_T_T_piecewise_construct_t_ref_tuple_i32_ref_ref::<Script>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __tree_node_f713 {
    #[inline]
    pub unsafe fn ctor_49d2(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_c8f5(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_1ad7 {
    #[inline]
    pub unsafe fn ctor_2d82(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_5adf(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_05fb {
    #[inline]
    pub unsafe fn ctor_853c(
        this: *mut Self,
        __na: allocator<Self>,
        __args: isize,
        __args_3: *mut InjectedScript_ProtocolPromiseHandler,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_d3f6(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64> {
    #[inline]
    pub unsafe fn ctor_f155(
        this: *mut Self,
        __na: allocator_c2e5,
        __args: piecewise_construct_t,
        __args_3: tuple_pair_i32_String16_ref,
        __args_4: __Cr_tuple_39ed7<*mut f64>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_c2e5>::construct_b3ce(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32> {
    #[inline]
    pub unsafe fn ctor_3ce4(
        this: *mut Self,
        __na: allocator_55cf,
        __args: piecewise_construct_t,
        __args_3: tuple_pair_i32_String16_ref,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_55cf>::construct_c4af(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32> {
    #[inline]
    pub unsafe fn ctor_3579(
        this: *mut Self,
        __na: allocator_9b4d,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_pair_usize_usize_ref_de7e6,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_9b4d>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_95cfb::<
            allocator_9b4d,
            pair<usize, usize>,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize> {
    #[inline]
    pub unsafe fn ctor_1d8e(
        this: *mut Self,
        __na: allocator_ce6d,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ce6d>::construct_78b4(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    #[inline]
    pub unsafe fn ctor_1c04(
        this: *mut Self,
        __na: allocator_28b7,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_28b7>::construct_f3d6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats> {
    #[inline]
    pub unsafe fn ctor_006d(this: *mut Self, __na: allocator_c6d6, __args: *mut pair_const_string_OrderedStats) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_c6d6>::construct_a862(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats> {
    #[inline]
    pub unsafe fn ctor_46e9(this: *mut Self, __na: allocator_f909, __args: *mut pair_const_string_PhaseStats) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f909>::construct_3280(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_73e4 {
    #[inline]
    pub unsafe fn ctor_41c0(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_332e(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_u8_u8_void_ptr {
    #[inline]
    pub unsafe fn ctor_7c56(this: *mut Self, __na: allocator<Self>, __args: u8, __args_3: i32) {
        let made_1 = __tree_node_base_void_ptr::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        allocator_traits::<allocator<Self>>::construct_pair_const_u8_u8_u8_ref_i32_0(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node___value_type_u32_bool_void_ptr {
    #[inline]
    pub unsafe fn ctor_a164(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut u32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_e6b3b::<
            *mut ZoneAllocator<Self>,
            u32,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_0f1e {
    #[inline]
    pub unsafe fn ctor_fdd3(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const u32>,
        __args_4: __Cr_tuple_39ed7<*mut usize>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_c128(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d> {
    #[inline]
    pub unsafe fn ctor_ea21(
        this: *mut Self,
        __na: *mut ZoneAllocator_7cd5,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut u32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator_7cd5>::construct_a0f8(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __tree_node_97ae {
    #[inline]
    pub unsafe fn ctor_9ebb(this: *mut Self, __na: *mut ZoneAllocator<Self>, __args: u32, __args_3: *mut Zone) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_344e(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap> {
    #[inline]
    pub unsafe fn ctor_c507(this: *mut Self, __na: allocator_4deb, __args: *mut pair_const_u32_NameMap) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_4deb>::construct_1eb2(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a> {
    #[inline]
    pub unsafe fn ctor_7154(
        this: *mut Self,
        __na: allocator_f4fb,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f4fb>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_25213::<
            *mut Isolate,
            DefaultForegroundTaskRunner,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_ed69(this: *mut Self, __na: allocator_f4fb, __args: *mut pair_Isolate_ptr_3e0a) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f4fb>::construct_2522(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_adf4 {
    #[inline]
    pub unsafe fn ctor_53b3(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_636b(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_3bdf {
    #[inline]
    pub unsafe fn ctor_8ac6(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut Block,
        __args_3: *mut BlockSourceRanges,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_7a83(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_aaca(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut JumpStatement,
        __args_3: *mut JumpStatementSourceRanges,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_8dbd(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_a8d9(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut Suspend,
        __args_3: *mut SuspendSourceRanges,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_6376(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_654e(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut SwitchStatement,
        __args_3: *mut SwitchStatementSourceRanges,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_ca6a(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_bce0(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut Throw,
        __args_3: *mut ThrowSourceRanges,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_a23e(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_5e68 {
    #[inline]
    pub unsafe fn ctor_3ad0(this: *mut Self, __na: *mut ZoneAllocator<Self>, __args: MoveKey, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_T_T_T_i32_ref_361::<*mut ZoneAllocator<Self>, MoveKey>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef> {
    #[inline]
    pub unsafe fn ctor_5064(
        this: *mut Self,
        __na: *mut ZoneAllocator_92ec,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Node>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator_92ec>::construct_6cb4(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __tree_node_f711 {
    #[inline]
    pub unsafe fn ctor_566f(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Node>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_f06c(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __tree_node_b09d {
    #[inline]
    pub unsafe fn ctor_50da(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_8379(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn ctor_5af3(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::__Cr_construct_T_T_T_361_1df41::<
            *mut ZoneAllocator<Self>,
            pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
        >(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_817c {
    #[inline]
    pub unsafe fn ctor_fdf8(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const OpIndex>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_c9cd7::<
            *mut ZoneAllocator<Self>,
            OpIndex,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_97bc {
    #[inline]
    pub unsafe fn ctor_b2ec(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const OpIndex>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_93b6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_bc6c {
    #[inline]
    pub unsafe fn ctor_8ad2(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const OpIndex>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_5b25d::<
            allocator<Self>,
            OpIndex,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_4a0d {
    #[inline]
    pub unsafe fn ctor_c9db(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __args_4: __Cr_tuple_39ed7<*mut *mut Zone>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_f0bb(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn ctor_836a(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut InlinedAllocation,
        __args_3: *mut Zone,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_ab7d(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94> {
    #[inline]
    pub unsafe fn ctor_c467(
        this: *mut Self,
        __na: *mut ZoneAllocator_2b9a,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Capture>,
        __args_4: __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<ZoneAllocator_2b9a>::construct_T_T_piecewise_construct_t_ref_T_T_361::<
            *mut ZoneAllocator_2b9a,
            *mut Capture,
            *mut ZoneList<i32>,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_e851 {
    #[inline]
    pub unsafe fn ctor_72c8(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *const NativeModuleCache_Key,
        __args_3: *mut optional_weak_ptr_NativeModule,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_deae(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_447c(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut NativeModuleCache_Key,
        __args_3: *const nullopt_t,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_9753(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_b6a4 {
    #[inline]
    pub unsafe fn ctor_c169(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const String16>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_tuple_String16_re_5e7cf::<
            DisassemblyCollectorImpl,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_2b94 {
    #[inline]
    pub unsafe fn ctor_945b(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *const String16,
        __args_3: *mut unique_ptr_Location,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_e1f1(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_3e1f {
    #[inline]
    pub unsafe fn ctor_f339(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const String16>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_b089(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_41f7(this: *mut Self, __na: allocator<Self>, __args: *const basic_string<i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_string_ptr_string_ref_361_6129b(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_1cda(this: *mut Self, __na: allocator<Self>, __args: *mut basic_string<i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __Cr___tree_node_c55ed<String16, String16> {
    #[inline]
    pub unsafe fn ctor_88f4(this: *mut Self, __na: allocator___tree_node_String16_void_ptr, __args: *const String16) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator___tree_node_String16_void_ptr>::construct_String16_ptr(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator_37d1> {
    #[inline]
    pub unsafe fn call___tree_node_1f21_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_37d1>::__Cr_destroy_T_T_372_41fd7(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_37d1>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_dbf3> {
    #[inline]
    pub unsafe fn call___tree_node_8e2d_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_dbf3>::destroy_pair_const_string_MeasureUnit_0(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_dbf3>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_d3eb>> {
    #[inline]
    pub unsafe fn call___tree_node_d3eb_ptr(this: *mut Self, __p: *mut __tree_node_d3eb) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_destroy_T_T_372_0dd5d::<f64>(
                *(*this).__na_,
                __tree_node_d3eb::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_84b9>> {
    #[inline]
    pub unsafe fn call___tree_node_84b9_ptr(this: *mut Self, __p: *mut __tree_node_84b9) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_84b9>>::destroy_fd44(
                *(*this).__na_,
                __tree_node_84b9::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_84b9>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_1ad7>> {
    #[inline]
    pub unsafe fn call___tree_node_1ad7_ptr(this: *mut Self, __p: *mut __tree_node_1ad7) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_1ad7>>::destroy_pair_const_i32_PerContextData_0(
                *(*this).__na_,
                __tree_node_1ad7::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_1ad7>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_05fb>> {
    #[inline]
    pub unsafe fn call___tree_node_05fb_ptr(this: *mut Self, __p: *mut __tree_node_05fb) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_05fb>>::destroy_2a52(
                *(*this).__na_,
                __tree_node_05fb::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_05fb>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_ecf5> {
    #[inline]
    pub unsafe fn call___tree_node_dafc_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<
            __value_type_string_unique_ptr_Calendar,
            pair_const_string_unique_ptr_Calendar,
        >,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_ecf5>::destroy_34ad(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_ecf5>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_54da> {
    #[inline]
    pub unsafe fn call___tree_node_efc7_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_54da>::destroy_5b5d(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_43e6, pair_const_string_d470>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_54da>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_beea> {
    #[inline]
    pub unsafe fn call___tree_node_8f77_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_beea>::destroy_349a(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_800c, pair_const_string_efc8>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_beea>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_c6d6> {
    #[inline]
    pub unsafe fn call___tree_node_8b9f_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_c6d6>::destroy_pair_const_string_OrderedStats_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_OrderedStats, pair_const_string_OrderedStats>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_c6d6>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_f909> {
    #[inline]
    pub unsafe fn call___tree_node_a0cb_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_f909>::destroy_pair_const_string_PhaseStats_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_PhaseStats, pair_const_string_PhaseStats>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_f909>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_9f1a>> {
    #[inline]
    pub unsafe fn call___tree_node_9f1a_ptr(this: *mut Self, __p: *mut __tree_node_9f1a) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_9f1a>>::destroy_e7fb(
                *(*this).__na_,
                __tree_node_9f1a::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_9f1a>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_0f1e>> {
    #[inline]
    pub unsafe fn call___tree_node_0f1e_ptr(this: *mut Self, __p: *mut __tree_node_0f1e) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_0f1e>>::destroy_c7ac(
                *(*this).__na_,
                __tree_node_0f1e::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_0f1e>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_4deb> {
    #[inline]
    pub unsafe fn call___tree_node_6a12_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_4deb>::destroy_pair_const_u32_NameMap_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_u32_NameMap, pair_const_u32_NameMap>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_4deb>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_43a7>> {
    #[inline]
    pub unsafe fn call___tree_node_43a7_ptr(this: *mut Self, __p: *mut __tree_node_43a7) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_43a7>>::destroy_397e(
                *(*this).__na_,
                __tree_node_43a7::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_43a7>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_f73a>> {
    #[inline]
    pub unsafe fn call___tree_node_f73a_ptr(this: *mut Self, __p: *mut __tree_node_f73a) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_f73a>>::destroy_5178(
                *(*this).__na_,
                __tree_node_f73a::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_f73a>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_f4fb> {
    #[inline]
    pub unsafe fn call___tree_node_81d7_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_f4fb>::__Cr_destroy_T_T_372_f17bb::<*mut Isolate, DefaultForegroundTaskRunner>(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_f4fb>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_97bc>> {
    #[inline]
    pub unsafe fn call___tree_node_97bc_ptr(this: *mut Self, __p: *mut __tree_node_97bc) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_97bc>>::destroy_40d1(
                *(*this).__na_,
                __tree_node_97bc::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_97bc>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_e851>> {
    #[inline]
    pub unsafe fn call___tree_node_e851_ptr(this: *mut Self, __p: *mut __tree_node_e851) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_e851>>::destroy_58e8(
                *(*this).__na_,
                __tree_node_e851::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_e851>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_b6a4>> {
    #[inline]
    pub unsafe fn call___tree_node_b6a4_ptr(this: *mut Self, __p: *mut __tree_node_b6a4) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_b6a4>>::destroy_bacb(
                *(*this).__na_,
                __tree_node_b6a4::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_b6a4>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_2b94>> {
    #[inline]
    pub unsafe fn call___tree_node_2b94_ptr(this: *mut Self, __p: *mut __tree_node_2b94) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_2b94>>::destroy_6549(
                *(*this).__na_,
                __tree_node_2b94::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_2b94>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_3e1f>> {
    #[inline]
    pub unsafe fn call___tree_node_3e1f_ptr(this: *mut Self, __p: *mut __tree_node_3e1f) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_3e1f>>::destroy_6f62(
                *(*this).__na_,
                __tree_node_3e1f::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_3e1f>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator___tree_node_String16_void_ptr> {
    #[inline]
    pub unsafe fn call___tree_node_String16_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<String16, String16>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator___tree_node_String16_void_ptr>::destroy_String16_ptr(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<String16, String16>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator___tree_node_String16_void_ptr>::__Cr_deallocate_T_T_usize_3a201(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_ca2a {
    #[inline]
    pub unsafe fn __Cr___alloc_const_24d52(
        this: *const Self,
    ) -> ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation {
        ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation::new_097b(*Self::__node_alloc_const::<
            ThreadIsolation_StlAllocator<__tree_node_8e5b>,
        >(this))
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_JitAllocation(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut ThreadIsolation_JitAllocation,
    ) -> pair<__tree_iterator_a99e, bool> {
        __try_key_extraction_usize_Lambda_d000(
            __tree_ca2a___emplace_unique_usize_ref_JitAllocation_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_ca2a___emplace_unique_usize_ref_JitAllocation_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_usize_ref_JitAllocation_ref(
        this: *mut Self,
        __p: __tree_const_iterator_7fff,
        __args: *const usize,
        __args_3: *mut ThreadIsolation_JitAllocation,
    ) -> pair<__tree_iterator_a99e, bool> {
        __try_key_extraction_usize_Lambda_4d7d(
            __tree_ca2a___emplace_hint_unique_usize_ref_JitAllocation_ref_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_ca2a___emplace_hint_unique_usize_ref_JitAllocation_ref_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_192b(
        this: *mut Self,
        mut __first: __map_iterator<__tree_iterator_a99e>,
        __last: __map_iterator<__tree_iterator_a99e>,
    ) {
        if __Cr_op_eq_T_T_414b9::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_8e5b>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                    unique_ptr_85d2::release(
                        &mut rt::scoped(Self::__construct_node_d171(
                            this,
                            __map_iterator::<__tree_iterator_a99e>::__Cr_op_deref_const_c8ca7(&raw const __first),
                        ))
                        .0,
                    ),
                ),
            );
            __map_iterator::<__tree_iterator_a99e>::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(
            __tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                Self::__root::<__tree_node_8e5b>(this),
            )),
        );
        while __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(__first, __last) {
            __try_key_extraction_usize_Lambda_5478(
                __tree_ca2a___insert_range_unique_192b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_ca2a___insert_range_unique_192b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_iterator::<__tree_iterator_a99e>::__Cr_op_deref_const_c8ca7(&raw const __first),
            );
            __map_iterator::<__tree_iterator_a99e>::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __Cr___lower_upper_bound_unique_impl_1_usize_usize_ref_const_1281_c2fea(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node_8e5b>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_7b82::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_7b82::__Cr_call_usize_ref_T_const_37b37(
                &raw const comp,
                *__v,
                __tree_node_8e5b::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_8e5b,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(
                    (*rt_).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(
                    (*rt_).base.__right_,
                );
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_8e5b,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_usize(this: *mut Self, __v: *const usize) -> __tree_iterator_a99e {
        __tree_iterator_a99e::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__Cr___lower_upper_bound_unique_impl_1_usize_usize_ref_const_1281_c2fea(this, __v),
        )
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_pair_const_usize_JitAllocation(
        this: *mut Self,
        __v: *const pair<usize, ThreadIsolation_JitAllocation>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_8e5b>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<usize, ThreadIsolation_JitAllocation>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_419a::__Cr_new_T_3e86d(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_419a::call_pair_const_usize_JitAllocation_ref(
                &raw const comp,
                __v,
                __tree_node_8e5b::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_8e5b,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(
                    (*nd).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_8e5b,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_usize(
        this: *mut Self,
        __hint: __tree_const_iterator_7fff,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const usize,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
            __hint,
            __tree_const_iterator_7fff::__Cr_new_T_f762f(Self::end::<__tree_node_8e5b>(this)),
        ) || (*Self::__Cr_value_comp_675a7(this)).__Cr_call_usize_ref_T_const_b0523(
            *__v,
            __tree_const_iterator_7fff::__Cr_op_deref_const_5e1ef(&raw const __hint),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
                prior,
                __tree_const_iterator_7fff::__Cr_new_T_f762f(Self::begin::<__tree_node_8e5b>(this)),
            ) || {
                let this_3 = Self::__Cr_value_comp_675a7(this) as *const __map_value_compare_usize_e9ea;
                let a_4 = __tree_const_iterator_7fff::__Cr_op_deref_const_5e1ef(__tree_const_iterator_7fff::op_dec(
                    &raw mut prior,
                ));
                (*this_3).__Cr_call_T_usize_ref_const_0b88f(a_4, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_, &raw mut (*__hint.__ptr_).__left_
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_8e5b>(prior.__ptr_)).base.__right_);
            }
            // __v <= *prev(__hint)
            return Self::__Cr___find_equal_usize_ref_1944_75e4d(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this)).__Cr_call_T_usize_ref_const_0b88f(
            __tree_const_iterator_7fff::__Cr_op_deref_const_5e1ef(&raw const __hint),
            *__v,
        ) {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
                __hint, 1,
            );
            if __Cr_op_eq_T_T_750d1::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
                next,
                __tree_const_iterator_7fff::__Cr_new_T_f762f(Self::end::<__tree_node_8e5b>(this)),
            ) || (*Self::__Cr_value_comp_675a7(this)).__Cr_call_usize_ref_T_const_b0523(
                *__v,
                __tree_const_iterator_7fff::__Cr_op_deref_const_5e1ef(&raw const next),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_7fff::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __tree_node_8e5b,
                        >(__hint.__ptr_))
                        .base
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__Cr___find_equal_usize_ref_1944_75e4d(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }

    pub unsafe fn __construct_node_usize_ref_JitAllocation_ref(
        this: *mut Self,
        __args: *const usize,
        __args_2: *mut ThreadIsolation_JitAllocation,
    ) -> unique_ptr_85d2 {
        let na = Self::__node_alloc::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>(this);
        let mut h = unique_ptr_85d2::new_T_T_176(
            allocator_traits::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>::__Cr_allocate_T_usize_47e27(na, 1),
            __tree_node_destructor::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_T_43_a0e8f::<
            usize,
            ThreadIsolation_JitAllocation,
            ThreadIsolation_StlAllocator<__tree_node_8e5b>,
            ThreadIsolation_StlAllocator<__tree_node_8e5b>,
        >(unique_ptr_85d2::op_deref(&raw const h), *na, *__args, *__args_2);
        (*unique_ptr_85d2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_d171(
        this: *mut Self,
        __args: *mut pair<usize, ThreadIsolation_JitAllocation>,
    ) -> unique_ptr_85d2 {
        let na = Self::__node_alloc::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>(this);
        let mut h = unique_ptr_85d2::new_T_T_176(
            allocator_traits::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>::__Cr_allocate_T_usize_47e27(na, 1),
            __tree_node_destructor::<ThreadIsolation_StlAllocator<__tree_node_8e5b>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_43_989d1::<
            usize,
            ThreadIsolation_JitAllocation,
            ThreadIsolation_StlAllocator<__tree_node_8e5b>,
            ThreadIsolation_StlAllocator<__tree_node_8e5b>,
        >(unique_ptr_85d2::op_deref(&raw const h), *na, __args);
        (*unique_ptr_85d2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __node_handle_merge_unique_8a38(this: *mut Self, __source: *mut Self) {
        let mut i = Self::begin::<__tree_node_8e5b>(__source);
        while __Cr_op_ne_T_T_a0ca9::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
            i,
            Self::end::<__tree_node_8e5b>(__source),
        ) {
            let src_ptr = __tree_iterator_a99e::__get_np(&raw const i);
            let mut parts =
                Self::__find_equal_pair_const_usize_JitAllocation(this, __tree_node_8e5b::__get_value(src_ptr));
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            __tree_iterator_a99e::op_inc(&raw mut i);
            if !(*child).is_null() {
                continue;
            }
            Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_8e5b>(__source, src_ptr);
            Self::__insert_node_at(
                this,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(src_ptr),
            );
        }
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_fb9c3(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_810ef(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<usize, ThreadIsolation_JitAllocation>, __tree_node_8e5b>(
            i,
            Self::end::<__tree_node_8e5b>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_85b33(this, __tree_const_iterator_7fff::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_Segment_7d6c {
    #[inline]
    pub unsafe fn __Cr___alloc_const_1eefe(this: *const Self) -> __Cr_allocator_Segment_030b8 {
        __Cr_allocator_Segment_030b8::new::<__Cr___tree_node_Segment_void_ptr_b157e>(*Self::__node_alloc_const::<
            allocator<__Cr___tree_node_Segment_void_ptr_b157e>,
        >(this))
    }

    pub unsafe fn swap___tree_Segment_7d6c_ref(this: *mut Self, __t: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut __tree_end_node___tree_node_base_void_ptr_ptr>(
            &raw mut (*this).__begin_node_,
            &raw mut (*__t).__begin_node_,
        );
        __Cr_swap_T_T_41_4e003::<__tree_end_node___tree_node_base_void_ptr_ptr>(
            &raw mut (*this).__end_node_,
            &raw mut (*__t).__end_node_,
        );
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, &raw mut (*__t).__size_);
        __Cr_swap_T_T_41_33367::<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>(
            this as *mut __Cr_less_Segment_8b330,
            __t as *mut __Cr_less_Segment_8b330,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = Self::__end_node(this);
        }
        if (*__t).__size_ == 0 {
            (*__t).__begin_node_ = Self::__end_node(__t);
        } else {
            (*(*Self::__end_node(__t)).__left_).__parent_ = Self::__end_node(__t);
        }
    }

    pub unsafe fn __node_handle_merge_unique_less_Segment(this: *mut Self, __source: *mut Self) {
        let mut i = Self::begin::<__Cr___tree_node_Segment_void_ptr_b157e>(__source);
        while __Cr_op_ne_T_T_a0ca9::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_b157e,
        >(i, Self::end::<__Cr___tree_node_Segment_void_ptr_b157e>(__source))
        {
            let src_ptr = __tree_iterator_Segment_0c0b::__get_np(&raw const i);
            let mut parts =
                Self::__find_equal_Segment_ref(this, __Cr___tree_node_Segment_void_ptr_b157e::__get_value(src_ptr));
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            __tree_iterator_Segment_0c0b::op_inc(&raw mut i);
            if !(*child).is_null() {
                continue;
            }
            Self::__Cr___remove_node_pointer_T_9e139::<__Cr___tree_node_Segment_void_ptr_b157e>(__source, src_ptr);
            Self::__insert_node_at(
                this,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_Segment_void_ptr_b157e,
                    __tree_node_base_void_ptr,
                >(src_ptr),
            );
        }
    }
}

impl __tree_WeakCallbackItem_8269 {
    #[inline]
    pub unsafe fn __Cr_value_comp_e150a(this: *mut Self) -> *const OldToNewRememberedSet_Struct {
        this as *const OldToNewRememberedSet_Struct
    }

    #[inline]
    pub unsafe fn __emplace_unique_WeakCallbackItem_ref(
        this: *mut Self,
        __args: *const MarkingWorklists_WeakCallbackItem,
    ) -> pair<__tree_iterator_WeakCallbackItem_d9f6, bool> {
        __try_key_extraction_WeakCallbackItem_a159(
            __tree_WeakCallbackItem_8269___emplace_unique_WeakCallbackItem_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_WeakCallbackItem_8269___emplace_unique_WeakCallbackItem_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_WeakCallbackItem(
        this: *mut Self,
        __v: *const MarkingWorklists_WeakCallbackItem,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_e150a(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            OldToNewRememberedSet_Struct,
            MarkingWorklists_WeakCallbackItem,
        >::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<OldToNewRememberedSet_Struct, MarkingWorklists_WeakCallbackItem>::call(&raw const comp, __v, __Cr___tree_node_c55ed::<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>::__get_value(nd));
            if __lazy_compare_result::<OldToNewRememberedSet_Struct, MarkingWorklists_WeakCallbackItem>::__Cr___less_const_9686e(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<OldToNewRememberedSet_Struct, MarkingWorklists_WeakCallbackItem>::__Cr___greater_const_1631a(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_6128 {
    #[inline]
    pub unsafe fn op_assign___tree_6128_ref(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_6128_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign___tree_6128_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy_T_9d725(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_0184>(
                (*Self::__end_node(this)).__left_,
            ),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_u32_731c::__Cr_op_assign_T_696b5(
            this as *mut __map_value_compare_u32_731c,
            __t as *mut __map_value_compare_u32_731c,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_d40f {
    #[inline]
    pub unsafe fn op_assign___tree_d40f_ref(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_d40f_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_34b66(this: *mut Self) {
        Self::destroy___tree_node_9f1a_ptr(this, Self::__root::<__tree_node_9f1a>(this));
    }

    #[inline]
    pub unsafe fn destroy___tree_node_9f1a_ptr(this: *mut Self, __nd: *mut __tree_node_9f1a) {
        __tree_d40f___tree_deleter::call___tree_node_9f1a_ptr(
            &mut __tree_d40f___tree_deleter::new(this as *mut allocator<__tree_node_9f1a>),
            __nd,
        );
    }

    pub unsafe fn __move_assign___tree_d40f_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::destroy___tree_node_9f1a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_9f1a>(
                (*Self::__end_node(this)).__left_,
            ),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_u32_88bb::__Cr_op_assign_T_696b5(
            this as *mut __map_value_compare_u32_88bb,
            __t as *mut __map_value_compare_u32_88bb,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_op_assign___tree_string_f36e_ref_7a37f(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_string_f36e_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_1076_27d9c(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_18099(
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_string_f36e___emplace_unique_string_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_string_ref_1076_f4709(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __try_key_extraction_string_Lambda_Lambda_string(
            __tree_string_f36e___emplace_unique_string_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_string_f36e___emplace_unique_string_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_const_string_ptr_eb1e(
        this: *mut Self,
        mut __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_string_void_ptr>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::release(
                        &mut rt::scoped(Self::__Cr___construct_node_string_ref_2042_a72ef(this, __first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_string_void_ptr,
            __tree_node_base_void_ptr,
        >(Self::__root::<__tree_node_string_void_ptr>(this))));
        while __first != __last {
            __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_5d250(
                __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_string_f36e___insert_range_unique_const_string_ptr_2494_Lambda {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr(this: *mut Self, __key: *const *const i8) -> __tree_iterator_string_d3f1 {
        let mut parts = Self::__find_equal_const_i8_ptr(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_string_void_ptr>(this);
        }
        __tree_iterator_string_d3f1::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr_find_const_i8_ptr_i8_ptr_ref_const_1267_02eea(
        this: *const Self,
        __key: *const *const i8,
    ) -> __tree_const_iterator_string_3d7e {
        let mut parts = Self::__Cr___find_equal_const_i8_ptr_i8_ptr_ref_const_1437_eb43b(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_string_void_ptr>(this);
        }
        __tree_const_iterator_string_3d7e::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr_find_string_string_ref_const_1267_61917(
        this: *const Self,
        __key: *const basic_string<i8>,
    ) -> __tree_const_iterator_string_3d7e {
        let mut parts = Self::__Cr___find_equal_string_string_ref_const_1437_f83b4(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_string_void_ptr>(this);
        }
        __tree_const_iterator_string_3d7e::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_const_i8_ptr_i8_ptr_ref_const_1437_eb43b(
        this: *const Self,
        __v: *const *const i8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_const_i8_ptr(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_string_string_ref_const_1437_f83b4(
        this: *const Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_string_ref_1944_8ac23(this as *mut Self, __v)
    }

    pub unsafe fn __move_assign___tree_string_f36e_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy___tree_node_string_void_ptr_ptr_6c173(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_string_void_ptr>(
                (*Self::__end_node(this)).__left_,
            ),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __Cr_less_755af::<basic_string<i8>>::__Cr_op_assign_T_73195(
            this as *mut __Cr_less_755af<basic_string<i8>>,
            *(__t as *mut __Cr_less_755af<basic_string<i8>>),
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }

    pub unsafe fn __find_equal_const_i8_ptr(
        this: *mut Self,
        __v: *const *const i8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_string_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_const_i8_ptr_string::call_i8_ptr_ref(
                *__v,
                __tree_node_string_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___count_unique_string_string_ref_const_2244_0b357(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> usize {
        let mut rt_ = Self::__root::<__tree_node_string_void_ptr>(this);
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_less_string_string_string::__Cr_call_string_ref_string_ref_6ab6d(
                    __k,
                    __tree_node_string_void_ptr::__get_value(rt_),
                );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_void_ptr,
                >((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_315e {
    #[inline]
    pub unsafe fn __Cr_dtor_b2fc7(this: *mut Self) {
        Self::destroy___tree_node_8e2d_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_e50d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d01, bool> {
        __try_key_extraction_const_string_8964(
            __tree_315e___emplace_unique_e50d_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_315e___emplace_unique_e50d_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_8e2d_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    ) {
        __tree_315e___tree_deleter::call___tree_node_8e2d_ptr(
            &mut __tree_315e___tree_deleter::new(this as *mut allocator_dbf3),
            __nd,
        );
    }

    pub unsafe fn __construct_node_6210(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_f057 {
        let na = Self::__node_alloc::<allocator_dbf3>(this);
        let mut h = unique_ptr_f057::new_T_T_176(
            allocator_traits::<allocator_dbf3>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_dbf3>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4b19(unique_ptr_f057::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_f057::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_4209 {
    #[inline]
    pub unsafe fn __Cr_dtor_b0a93(this: *mut Self) {
        Self::destroy___tree_node_d3eb_ptr(this, Self::__root::<__tree_node_d3eb>(this));
    }

    #[inline]
    pub unsafe fn destroy___tree_node_d3eb_ptr(this: *mut Self, __nd: *mut __tree_node_d3eb) {
        __tree_4209___tree_deleter::call___tree_node_d3eb_ptr(
            &mut __tree_4209___tree_deleter::new(this as *mut allocator<__tree_node_d3eb>),
            __nd,
        );
    }

    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high_pair_const_f64_unique_ptr_Task_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair<f64, __Cr_unique_ptr_Task_abff1>,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__tree_node_d3eb>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this))
                    .call_pair_const_f64_unique_ptr_Task_ref(*__v, *__tree_node_d3eb::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d3eb>(
                            (*nd).base.base.__left_,
                        );
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_d3eb,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d3eb>(
                        (*nd).base.__right_,
                    );
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_d3eb,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __emplace_multi_f64_ref_unique_ptr_Task(
        this: *mut Self,
        __args: *mut f64,
        __args_2: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __tree_iterator_0941 {
        let mut h = Self::__Cr___construct_node_T_T_2042_3f911(this, __args, __args_2);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child = Self::__find_leaf_high_pair_const_f64_unique_ptr_Task_ref(
            this,
            &raw mut parent,
            __tree_node_d3eb::__get_value(unique_ptr_34a6::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_d3eb, __tree_node_base_void_ptr>(
                unique_ptr_34a6::__Cr_get_const_01239(&raw const h),
            ),
        );
        __tree_iterator_0941::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<__tree_node_d3eb>(
            unique_ptr_34a6::release(&raw mut h),
        ))
    }

    pub unsafe fn erase___tree_const_iterator_1f29(
        this: *mut Self,
        __p: __tree_const_iterator_1f29,
    ) -> __tree_iterator_0941 {
        let np = __tree_const_iterator_1f29::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_d3eb>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_d3eb>>(this);
        allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_destroy_T_T_372_0dd5d::<f64>(
            *na,
            __tree_const_iterator_1f29::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<f64, __Cr_unique_ptr_Task_abff1>,
        );
        allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_d3a3 {
    #[inline]
    pub unsafe fn __Cr_dtor_0fbd7(this: *mut Self) {
        Self::destroy___tree_node_84b9_ptr(this, Self::__root::<__tree_node_84b9>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_676c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_be99, bool> {
        __try_key_extraction_i32_Lambda_d44f(
            __tree_d3a3___emplace_unique_676c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_d3a3___emplace_unique_676c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_84b9_ptr(this: *mut Self, __nd: *mut __tree_node_84b9) {
        __tree_d3a3___tree_deleter::call___tree_node_84b9_ptr(
            &mut __tree_d3a3___tree_deleter::new(this as *mut allocator<__tree_node_84b9>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_a70c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_1a91 {
        let na = Self::__node_alloc::<allocator<__tree_node_84b9>>(this);
        let mut h = unique_ptr_1a91::new_T_T_176(
            allocator_traits::<allocator<__tree_node_84b9>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_84b9>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_44be(unique_ptr_1a91::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_1a91::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a958 {
    #[inline]
    pub unsafe fn __Cr_dtor_18344(this: *mut Self) {
        Self::destroy___tree_node_1ad7_ptr(this, Self::__root::<__tree_node_1ad7>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_a4cb(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e942, bool> {
        __try_key_extraction_i32_Lambda_2f88(
            __tree_a958___emplace_unique_a4cb_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a958___emplace_unique_a4cb_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_1ad7_ptr(this: *mut Self, __nd: *mut __tree_node_1ad7) {
        __tree_a958___tree_deleter::call___tree_node_1ad7_ptr(
            &mut __tree_a958___tree_deleter::new(this as *mut allocator<__tree_node_1ad7>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_1c4b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_cd43 {
        let na = Self::__node_alloc::<allocator<__tree_node_1ad7>>(this);
        let mut h = unique_ptr_cd43::new_T_T_176(
            allocator_traits::<allocator<__tree_node_1ad7>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_1ad7>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6040(unique_ptr_cd43::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cd43::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_a3c3(
        this: *mut Self,
        __p: __tree_const_iterator_a3c3,
    ) -> __tree_iterator_e942 {
        let np = __tree_const_iterator_a3c3::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_1ad7>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_1ad7>>(this);
        allocator_traits::<allocator<__tree_node_1ad7>>::destroy_pair_const_i32_PerContextData_0(
            *na,
            __tree_const_iterator_a3c3::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<i32, V8ConsoleMessageStorage_PerContextData>,
        );
        allocator_traits::<allocator<__tree_node_1ad7>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_d5ace(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_81681(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<i32, V8ConsoleMessageStorage_PerContextData>, __tree_node_1ad7>(
            i,
            Self::end::<__tree_node_1ad7>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_a3c3(this, __tree_const_iterator_a3c3::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_495b {
    #[inline]
    pub unsafe fn __Cr_dtor_a5582(this: *mut Self) {
        Self::destroy___tree_node_05fb_ptr(this, Self::__root::<__tree_node_05fb>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_isize_ref_cacc(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut InjectedScript_ProtocolPromiseHandler,
    ) -> pair<__tree_iterator_a7fc, bool> {
        __try_key_extraction_isize_Lambda_3b4d(
            __tree_495b___emplace_unique_isize_ref_cacc_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_495b___emplace_unique_isize_ref_cacc_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_isize_isize_ref_1259_3dd49(this: *mut Self, __key: *const isize) -> __tree_iterator_a7fc {
        let mut parts = Self::__Cr___find_equal_isize_isize_ref_1944_7a5fe(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_05fb>(this);
        }
        __tree_iterator_a7fc::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_05fb,
        >(*match_))
    }

    #[inline]
    pub unsafe fn find_isize_const(this: *const Self, __key: *const isize) -> __tree_const_iterator_055c {
        let mut parts = Self::__find_equal_isize_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_05fb>(this);
        }
        __tree_const_iterator_055c::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_05fb,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_isize_const(
        this: *const Self,
        __v: *const isize,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_isize_isize_ref_1944_7a5fe(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy___tree_node_05fb_ptr(this: *mut Self, __nd: *mut __tree_node_05fb) {
        __tree_495b___tree_deleter::call___tree_node_05fb_ptr(
            &mut __tree_495b___tree_deleter::new(this as *mut allocator<__tree_node_05fb>),
            __nd,
        );
    }

    pub unsafe fn __Cr___find_equal_isize_isize_ref_1944_7a5fe(
        this: *mut Self,
        __v: *const isize,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_05fb>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<isize, unique_ptr_ProtocolPromiseHandler>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_1b5d::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_1b5d::call_isize_ref(
                &raw const comp,
                *__v,
                *__tree_node_05fb::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_05fb,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_05fb>(
                    (*nd).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_05fb,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_05fb>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_05fb, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_isize_ref_2b67(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut InjectedScript_ProtocolPromiseHandler,
    ) -> unique_ptr_0e3c {
        let na = Self::__node_alloc::<allocator<__tree_node_05fb>>(this);
        let mut h = unique_ptr_0e3c::new_T_T_176(
            allocator_traits::<allocator<__tree_node_05fb>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_05fb>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5fda(unique_ptr_0e3c::op_deref(&raw const h), *na, *__args, *__args_2);
        (*unique_ptr_0e3c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_055c(
        this: *mut Self,
        __p: __tree_const_iterator_055c,
    ) -> __tree_iterator_a7fc {
        let np = __tree_const_iterator_055c::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_05fb>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_05fb>>(this);
        allocator_traits::<allocator<__tree_node_05fb>>::destroy_2a52(
            *na,
            __tree_const_iterator_055c::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<isize, unique_ptr_ProtocolPromiseHandler>,
        );
        allocator_traits::<allocator<__tree_node_05fb>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_isize(this: *mut Self, __k: *const isize) -> usize {
        let i = Self::__Cr_find_isize_isize_ref_1259_3dd49(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<isize, unique_ptr_ProtocolPromiseHandler>, __tree_node_05fb>(
            i,
            Self::end::<__tree_node_05fb>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_055c(this, __tree_const_iterator_055c::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_abb5 {
    #[inline]
    pub unsafe fn __Cr_dtor_3f7d6(this: *mut Self) {
        Self::destroy___tree_node_dafc_ptr(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy___tree_node_dafc_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<
            __value_type_string_unique_ptr_Calendar,
            pair_const_string_unique_ptr_Calendar,
        >,
    ) {
        __tree_abb5___tree_deleter::call___tree_node_dafc_ptr(
            &mut __tree_abb5___tree_deleter::new(this as *mut allocator_ecf5),
            __nd,
        );
    }
}

impl __tree_394d {
    #[inline]
    pub unsafe fn __Cr_dtor_b6468(this: *mut Self) {
        Self::destroy___tree_node_efc7_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy___tree_node_efc7_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
    ) {
        __tree_394d___tree_deleter::call___tree_node_efc7_ptr(
            &mut __tree_394d___tree_deleter::new(this as *mut allocator_54da),
            __nd,
        );
    }
}

impl __tree_b65c {
    #[inline]
    pub unsafe fn __Cr_dtor_60246(this: *mut Self) {
        Self::destroy___tree_node_8f77_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy___tree_node_8f77_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
    ) {
        __tree_b65c___tree_deleter::call___tree_node_8f77_ptr(
            &mut __tree_b65c___tree_deleter::new(this as *mut allocator_beea),
            __nd,
        );
    }
}

impl __tree_6fc1 {
    #[inline]
    pub unsafe fn __Cr_dtor_08c44(this: *mut Self) {
        Self::destroy___tree_node_8b9f_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_OrderedStats(
        this: *mut Self,
        __args: *mut pair_const_string_OrderedStats,
    ) -> pair<__tree_iterator_d8a4, bool> {
        __try_key_extraction_string_Lambda_9445(
            __tree_6fc1___emplace_unique_pair_string_OrderedStats_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_6fc1___emplace_unique_pair_string_OrderedStats_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_8b9f_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    ) {
        __tree_6fc1___tree_deleter::call___tree_node_8b9f_ptr(
            &mut __tree_6fc1___tree_deleter::new(this as *mut allocator_c6d6),
            __nd,
        );
    }

    pub unsafe fn __construct_node_pair_string_OrderedStats(
        this: *mut Self,
        __args: *mut pair_const_string_OrderedStats,
    ) -> unique_ptr_73d9 {
        let na = Self::__node_alloc::<allocator_c6d6>(this);
        let mut h = unique_ptr_73d9::new_T_T_176(
            allocator_traits::<allocator_c6d6>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_c6d6>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_caeb(unique_ptr_73d9::op_deref(&raw const h), *na, __args);
        (*unique_ptr_73d9::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_d41f {
    #[inline]
    pub unsafe fn __Cr_dtor_d8d14(this: *mut Self) {
        Self::destroy___tree_node_a0cb_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_PhaseStats(
        this: *mut Self,
        __args: *mut pair_const_string_PhaseStats,
    ) -> pair<__tree_iterator_e782, bool> {
        __try_key_extraction_string_Lambda_9668(
            __tree_d41f___emplace_unique_pair_string_PhaseStats_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_d41f___emplace_unique_pair_string_PhaseStats_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_a0cb_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    ) {
        __tree_d41f___tree_deleter::call___tree_node_a0cb_ptr(
            &mut __tree_d41f___tree_deleter::new(this as *mut allocator_f909),
            __nd,
        );
    }

    pub unsafe fn __construct_node_pair_string_PhaseStats(
        this: *mut Self,
        __args: *mut pair_const_string_PhaseStats,
    ) -> unique_ptr_111b {
        let na = Self::__node_alloc::<allocator_f909>(this);
        let mut h = unique_ptr_111b::new_T_T_176(
            allocator_traits::<allocator_f909>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_f909>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_315c(unique_ptr_111b::op_deref(&raw const h), *na, __args);
        (*unique_ptr_111b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_1744 {
    #[inline]
    pub unsafe fn __Cr_dtor_04e57(this: *mut Self) {
        Self::destroy___tree_node_0f1e_ptr(this, Self::__root::<__tree_node_0f1e>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_10e3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_39ed7<*mut usize>,
    ) -> pair<__tree_iterator_8dfa, bool> {
        __try_key_extraction_u32_Lambda_b896(
            __tree_1744___emplace_unique_10e3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_1744___emplace_unique_10e3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_0f1e_ptr(this: *mut Self, __nd: *mut __tree_node_0f1e) {
        __tree_1744___tree_deleter::call___tree_node_0f1e_ptr(
            &mut __tree_1744___tree_deleter::new(this as *mut allocator<__tree_node_0f1e>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_76cf(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_39ed7<*mut usize>,
    ) -> unique_ptr_477b {
        let na = Self::__node_alloc::<allocator<__tree_node_0f1e>>(this);
        let mut h = unique_ptr_477b::new_T_T_176(
            allocator_traits::<allocator<__tree_node_0f1e>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_0f1e>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5809(unique_ptr_477b::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_477b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_c4d6 {
    #[inline]
    pub unsafe fn __Cr_dtor_1a05a(this: *mut Self) {
        Self::destroy___tree_node_6a12_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_u32_NameMap(
        this: *mut Self,
        __args: *mut pair_const_u32_NameMap,
    ) -> pair<__tree_iterator_2812, bool> {
        __try_key_extraction_u32_Lambda_3b31(
            __tree_c4d6___emplace_unique_pair_u32_NameMap_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c4d6___emplace_unique_pair_u32_NameMap_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_6a12_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    ) {
        __tree_c4d6___tree_deleter::call___tree_node_6a12_ptr(
            &mut __tree_c4d6___tree_deleter::new(this as *mut allocator_4deb),
            __nd,
        );
    }

    pub unsafe fn __construct_node_pair_u32_NameMap(
        this: *mut Self,
        __args: *mut pair_const_u32_NameMap,
    ) -> unique_ptr_b46c {
        let na = Self::__node_alloc::<allocator_4deb>(this);
        let mut h = unique_ptr_b46c::new_T_T_176(
            allocator_traits::<allocator_4deb>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_4deb>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_a08f(unique_ptr_b46c::op_deref(&raw const h), *na, __args);
        (*unique_ptr_b46c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_3988 {
    #[inline]
    pub unsafe fn __Cr_dtor_20401(this: *mut Self) {
        Self::destroy___tree_node_43a7_ptr(this, Self::__root::<__tree_node_43a7>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_72c2(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut unique_ptr_AllocationNode,
    ) -> pair<__tree_iterator_5a2f, bool> {
        __try_key_extraction_usize_Lambda_9615(
            __tree_3988___emplace_unique_usize_ref_72c2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3988___emplace_unique_usize_ref_72c2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_43a7_ptr(this: *mut Self, __nd: *mut __tree_node_43a7) {
        __tree_3988___tree_deleter::call___tree_node_43a7_ptr(
            &mut __tree_3988___tree_deleter::new(this as *mut allocator<__tree_node_43a7>),
            __nd,
        );
    }

    pub unsafe fn erase___tree_const_iterator_5899(
        this: *mut Self,
        __p: __tree_const_iterator_5899,
    ) -> __tree_iterator_5a2f {
        let np = __tree_const_iterator_5899::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_43a7>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_43a7>>(this);
        allocator_traits::<allocator<__tree_node_43a7>>::destroy_397e(
            *na,
            __tree_const_iterator_5899::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<usize, unique_ptr_AllocationNode>,
        );
        allocator_traits::<allocator<__tree_node_43a7>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_b9ea4(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_091df(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<usize, unique_ptr_AllocationNode>, __tree_node_43a7>(
            i,
            Self::end::<__tree_node_43a7>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_5899(this, __tree_const_iterator_5899::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_4dd3 {
    #[inline]
    pub unsafe fn __Cr_dtor_49095(this: *mut Self) {
        Self::destroy___tree_node_f73a_ptr(this, Self::__root::<__tree_node_f73a>(this));
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_usize_unique_ptr_WasmCode(
        this: *mut Self,
        __p: __tree_const_iterator_238d,
        __args: *mut usize,
        __args_3: *mut unique_ptr_WasmCode,
    ) -> pair<__tree_iterator_af71, bool> {
        __try_key_extraction_usize_Lambda_9a20(
            __tree_4dd3___emplace_hint_unique_usize_unique_ptr_WasmCode_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_4dd3___emplace_hint_unique_usize_unique_ptr_WasmCode_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_f73a_ptr(this: *mut Self, __nd: *mut __tree_node_f73a) {
        __tree_4dd3___tree_deleter::call___tree_node_f73a_ptr(
            &mut __tree_4dd3___tree_deleter::new(this as *mut allocator<__tree_node_f73a>),
            __nd,
        );
    }

    pub unsafe fn erase___tree_const_iterator_238d(
        this: *mut Self,
        __p: __tree_const_iterator_238d,
    ) -> __tree_iterator_af71 {
        let np = __tree_const_iterator_238d::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_f73a>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_f73a>>(this);
        allocator_traits::<allocator<__tree_node_f73a>>::destroy_5178(
            *na,
            __tree_const_iterator_238d::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<usize, unique_ptr_WasmCode>,
        );
        allocator_traits::<allocator<__tree_node_f73a>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_189c9(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_091df(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<usize, unique_ptr_WasmCode>, __tree_node_f73a>(
            i,
            Self::end::<__tree_node_f73a>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_238d(this, __tree_const_iterator_238d::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_c0e8 {
    #[inline]
    pub unsafe fn __Cr_dtor_3f269(this: *mut Self) {
        Self::destroy___tree_node_81d7_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_2b65(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5bfd, bool> {
        __try_key_extraction_Isolate_ptr_0635(
            __tree_c0e8___emplace_unique_2b65_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c0e8___emplace_unique_2b65_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_859f(
        this: *mut Self,
        __args: *mut pair_Isolate_ptr_3e0a,
    ) -> pair<__tree_iterator_5bfd, bool> {
        __try_key_extraction_Isolate_ptr_a92c(
            __tree_c0e8___emplace_unique_859f_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c0e8___emplace_unique_859f_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_81d7_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    ) {
        __tree_c0e8___tree_deleter::call___tree_node_81d7_ptr(
            &mut __tree_c0e8___tree_deleter::new(this as *mut allocator_f4fb),
            __nd,
        );
    }

    pub unsafe fn __construct_node_e50d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_33c8 {
        let na = Self::__node_alloc::<allocator_f4fb>(this);
        let mut h = unique_ptr_33c8::new_T_T_176(
            allocator_traits::<allocator_f4fb>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_f4fb>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_b30d(unique_ptr_33c8::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_33c8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_811b(this: *mut Self, __args: *mut pair_Isolate_ptr_3e0a) -> unique_ptr_33c8 {
        let na = Self::__node_alloc::<allocator_f4fb>(this);
        let mut h = unique_ptr_33c8::new_T_T_176(
            allocator_traits::<allocator_f4fb>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_f4fb>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_286f(unique_ptr_33c8::op_deref(&raw const h), *na, __args);
        (*unique_ptr_33c8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_b46a(
        this: *mut Self,
        __p: __tree_const_iterator_b46a,
    ) -> __tree_iterator_5bfd {
        let np = __tree_const_iterator_b46a::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<
            __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
        >(this, np);
        let na = Self::__node_alloc::<allocator_f4fb>(this);
        allocator_traits::<allocator_f4fb>::__Cr_destroy_T_T_372_f17bb::<*mut Isolate, DefaultForegroundTaskRunner>(
            *na,
            __tree_const_iterator_b46a::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut pair_Isolate_ptr_3e0a,
        );
        allocator_traits::<allocator_f4fb>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_e08b {
    #[inline]
    pub unsafe fn __Cr_dtor_c8b3c(this: *mut Self) {
        Self::destroy___tree_node_97bc_ptr(this, Self::__root::<__tree_node_97bc>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_f21e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_96fd, bool> {
        __try_key_extraction_OpIndex_Lambda_8f83(
            __tree_e08b___emplace_unique_f21e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e08b___emplace_unique_f21e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn find_OpIndex(this: *mut Self, __key: *const OpIndex) -> __tree_iterator_96fd {
        let mut parts = Self::__Cr___find_equal_OpIndex_OpIndex_ref_1944_5c316(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_97bc>(this);
        }
        __tree_iterator_96fd::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_97bc,
        >(*match_))
    }

    #[inline]
    pub unsafe fn destroy___tree_node_97bc_ptr(this: *mut Self, __nd: *mut __tree_node_97bc) {
        __tree_e08b___tree_deleter::call___tree_node_97bc_ptr(
            &mut __tree_e08b___tree_deleter::new(this as *mut allocator<__tree_node_97bc>),
            __nd,
        );
    }

    pub unsafe fn __Cr___find_equal_OpIndex_OpIndex_ref_1944_5c316(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_97bc>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_5d92::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_5d92::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_97bc::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___less_const_df470(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_97bc,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97bc>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___greater_const_1cc59(&raw const comp_res)
            {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_97bc,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97bc>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_97bc, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_7db3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_794c_e794c {
        let na = Self::__node_alloc::<allocator<__tree_node_97bc>>(this);
        let mut h = __Cr_unique_ptr_794c_e794c::new_T_T_176(
            allocator_traits::<allocator<__tree_node_97bc>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_97bc>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0762(__Cr_unique_ptr_794c_e794c::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_794c_e794c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_8717(
        this: *mut Self,
        __p: __tree_const_iterator_8717,
    ) -> __tree_iterator_96fd {
        let np = __tree_const_iterator_8717::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_97bc>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_97bc>>(this);
        allocator_traits::<allocator<__tree_node_97bc>>::destroy_40d1(
            *na,
            __tree_const_iterator_8717::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>,
        );
        allocator_traits::<allocator<__tree_node_97bc>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_697a {
    #[inline]
    pub unsafe fn __Cr_dtor_00cdb(this: *mut Self) {
        Self::destroy___tree_node_e851_ptr(this, Self::__root::<__tree_node_e851>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_Key_ref_bc02(
        this: *mut Self,
        __args: *const NativeModuleCache_Key,
        __args_2: *mut optional_weak_ptr_NativeModule,
    ) -> pair<__tree_iterator_4a96, bool> {
        __try_key_extraction_Key_Lambda_5d50(
            __tree_697a___emplace_unique_Key_ref_bc02_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_697a___emplace_unique_Key_ref_bc02_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Key_ref_nullopt_t_ref(
        this: *mut Self,
        __args: *mut NativeModuleCache_Key,
        __args_2: *const nullopt_t,
    ) -> pair<__tree_iterator_4a96, bool> {
        __try_key_extraction_Key_Lambda_8041(
            __tree_697a___emplace_unique_Key_ref_nullopt_t_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_697a___emplace_unique_Key_ref_nullopt_t_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_Key_Key_ref_1259_be432(
        this: *mut Self,
        __key: *const NativeModuleCache_Key,
    ) -> __tree_iterator_4a96 {
        let mut parts = Self::__Cr___find_equal_Key_Key_ref_1944_ee0e6(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_e851>(this);
        }
        __tree_iterator_4a96::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_e851,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_Key(
        this: *const Self,
        __v: *const NativeModuleCache_Key,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node_e851>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_284b::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_284b::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_e851::__get_value(rt_),
            );
            if __lazy_compare_result_less_Key_Key_Key::__Cr___less_const_d1ce8(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_e851,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(
                    (*rt_).base.base.__left_,
                );
            } else if __lazy_compare_result_less_Key_Key_Key::__Cr___greater_const_764ad(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(
                    (*rt_).base.__right_,
                );
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_e851,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_Key(this: *mut Self, __v: *const NativeModuleCache_Key) -> __tree_iterator_4a96 {
        __tree_iterator_4a96::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_Key(this, __v),
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_e851_ptr(this: *mut Self, __nd: *mut __tree_node_e851) {
        __tree_697a___tree_deleter::call___tree_node_e851_ptr(
            &mut __tree_697a___tree_deleter::new(this as *mut allocator<__tree_node_e851>),
            __nd,
        );
    }

    pub unsafe fn __Cr___find_equal_Key_Key_ref_1944_ee0e6(
        this: *mut Self,
        __v: *const NativeModuleCache_Key,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_e851>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<NativeModuleCache_Key, optional_weak_ptr_NativeModule>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_95cb::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_95cb::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_e851::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, NativeModuleCache_Key>::__Cr___less_const_6dcad(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_e851,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, NativeModuleCache_Key>::__Cr___greater_const_3e899(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_e851,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_e851, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_Key_ref_44f5(
        this: *mut Self,
        __args: *const NativeModuleCache_Key,
        __args_2: *mut optional_weak_ptr_NativeModule,
    ) -> unique_ptr_0dca {
        let na = Self::__node_alloc::<allocator<__tree_node_e851>>(this);
        let mut h = unique_ptr_0dca::new_T_T_176(
            allocator_traits::<allocator<__tree_node_e851>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_e851>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8bce(unique_ptr_0dca::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_0dca::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_Key_ref_nullopt_t_ref(
        this: *mut Self,
        __args: *mut NativeModuleCache_Key,
        __args_2: *const nullopt_t,
    ) -> unique_ptr_0dca {
        let na = Self::__node_alloc::<allocator<__tree_node_e851>>(this);
        let mut h = unique_ptr_0dca::new_T_T_176(
            allocator_traits::<allocator<__tree_node_e851>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_e851>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_d230(unique_ptr_0dca::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_0dca::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_81d0(
        this: *mut Self,
        __p: __tree_const_iterator_81d0,
    ) -> __tree_iterator_4a96 {
        let np = __tree_const_iterator_81d0::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_e851>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_e851>>(this);
        allocator_traits::<allocator<__tree_node_e851>>::destroy_58e8(
            *na,
            __tree_const_iterator_81d0::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
        );
        allocator_traits::<allocator<__tree_node_e851>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_Key_Key_ref_2222_7c40c(
        this: *mut Self,
        __k: *const NativeModuleCache_Key,
    ) -> usize {
        let i = Self::__Cr_find_Key_Key_ref_1259_be432(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<NativeModuleCache_Key, optional_weak_ptr_NativeModule>, __tree_node_e851>(
            i,
            Self::end::<__tree_node_e851>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_81d0(this, __tree_const_iterator_81d0::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_9bbe {
    #[inline]
    pub unsafe fn __Cr_dtor_ecb02(this: *mut Self) {
        Self::destroy___tree_node_b6a4_ptr(this, Self::__root::<__tree_node_b6a4>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_5e26(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const String16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ff84, bool> {
        __try_key_extraction_String16_Lambda_ba58(
            __tree_9bbe___emplace_unique_5e26_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_9bbe___emplace_unique_5e26_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_b6a4_ptr(this: *mut Self, __nd: *mut __tree_node_b6a4) {
        __tree_9bbe___tree_deleter::call___tree_node_b6a4_ptr(
            &mut __tree_9bbe___tree_deleter::new(this as *mut allocator<__tree_node_b6a4>),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_a75a7(this: *mut Self) {
        Self::destroy___tree_node_b6a4_ptr(this, Self::__root::<__tree_node_b6a4>(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_cad3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const String16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_67ac {
        let na = Self::__node_alloc::<allocator<__tree_node_b6a4>>(this);
        let mut h = unique_ptr_67ac::new_T_T_176(
            allocator_traits::<allocator<__tree_node_b6a4>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_b6a4>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7f24(unique_ptr_67ac::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_67ac::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_5a0c(
        this: *mut Self,
        __p: __tree_const_iterator_5a0c,
    ) -> __tree_iterator_ff84 {
        let np = __tree_const_iterator_5a0c::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_b6a4>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_b6a4>>(this);
        allocator_traits::<allocator<__tree_node_b6a4>>::destroy_bacb(
            *na,
            __tree_const_iterator_5a0c::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<String16, unique_ptr_DisassemblyCollectorImpl>,
        );
        allocator_traits::<allocator<__tree_node_b6a4>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_0a02 {
    #[inline]
    pub unsafe fn __Cr_dtor_3dfca(this: *mut Self) {
        Self::destroy___tree_node_2b94_ptr(this, Self::__root::<__tree_node_2b94>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_String16_ref_unique_ptr_Location(
        this: *mut Self,
        __args: *const String16,
        __args_2: *mut unique_ptr_Location,
    ) -> pair<__tree_iterator_178d, bool> {
        __try_key_extraction_String16_Lambda_e45f(
            __tree_0a02___emplace_unique_String16_ref_unique_ptr_Location_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_0a02___emplace_unique_String16_ref_unique_ptr_Location_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_2b94_ptr(this: *mut Self, __nd: *mut __tree_node_2b94) {
        __tree_0a02___tree_deleter::call___tree_node_2b94_ptr(
            &mut __tree_0a02___tree_deleter::new(this as *mut allocator<__tree_node_2b94>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_String16_ref_unique_ptr_Location(
        this: *mut Self,
        __args: *const String16,
        __args_2: *mut unique_ptr_Location,
    ) -> unique_ptr_2497 {
        let na = Self::__node_alloc::<allocator<__tree_node_2b94>>(this);
        let mut h = unique_ptr_2497::new_T_T_176(
            allocator_traits::<allocator<__tree_node_2b94>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_2b94>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7a45(unique_ptr_2497::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_2497::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_5132 {
    #[inline]
    pub unsafe fn __Cr_dtor_f8972(this: *mut Self) {
        Self::destroy___tree_node_3e1f_ptr(this, Self::__root::<__tree_node_3e1f>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_d98d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const String16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_48e7, bool> {
        __try_key_extraction_String16_Lambda_6f2b(
            __tree_5132___emplace_unique_d98d_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5132___emplace_unique_d98d_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_3e1f_ptr(this: *mut Self, __nd: *mut __tree_node_3e1f) {
        __tree_5132___tree_deleter::call___tree_node_3e1f_ptr(
            &mut __tree_5132___tree_deleter::new(this as *mut allocator<__tree_node_3e1f>),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_3de75(this: *mut Self) {
        Self::destroy___tree_node_3e1f_ptr(this, Self::__root::<__tree_node_3e1f>(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_ec1b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const String16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_b0cd {
        let na = Self::__node_alloc::<allocator<__tree_node_3e1f>>(this);
        let mut h = unique_ptr_b0cd::new_T_T_176(
            allocator_traits::<allocator<__tree_node_3e1f>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_3e1f>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1665(unique_ptr_b0cd::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b0cd::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_b8db(
        this: *mut Self,
        __p: __tree_const_iterator_b8db,
    ) -> __tree_iterator_48e7 {
        let np = __tree_const_iterator_b8db::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_3e1f>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_3e1f>>(this);
        allocator_traits::<allocator<__tree_node_3e1f>>::destroy_6f62(
            *na,
            __tree_const_iterator_b8db::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
        );
        allocator_traits::<allocator<__tree_node_3e1f>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_String16_f71d {
    #[inline]
    pub unsafe fn __Cr_dtor_60e86(this: *mut Self) {
        Self::destroy___tree_node_String16_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<String16, String16>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_String16_ref(
        this: *mut Self,
        __p: __tree_const_iterator_String16_d93e,
        __args: *const String16,
    ) -> pair<__tree_iterator_String16_7ea0, bool> {
        __try_key_extraction_String16_Lambda_1c48(
            __tree_String16_f71d___emplace_hint_unique_String16_ref_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_String16_f71d___emplace_hint_unique_String16_ref_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_String16(this: *mut Self, __key: *const String16) -> __tree_iterator_String16_7ea0 {
        let mut parts = Self::__find_equal_String16(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<String16, String16>>(this);
        }
        __tree_iterator_String16_7ea0::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<String16, String16>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn destroy___tree_node_String16_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<String16, String16>,
    ) {
        __tree_String16_f71d___tree_deleter::call___tree_node_String16_void_ptr_ptr(
            &mut __tree_String16_f71d___tree_deleter::new(this as *mut allocator___tree_node_String16_void_ptr),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_abff0(this: *mut Self) {
        Self::destroy___tree_node_String16_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<String16, String16>>(this),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __find_equal_String16(
        this: *mut Self,
        __v: *const String16,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<String16, String16>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<String16>(*Self::__Cr_value_comp_675a7(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, String16>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, String16>::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<String16, String16>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, String16>::__Cr___less_const_aa49b(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<String16, String16>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<String16, String16>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, String16>::__Cr___greater_const_1fd34(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<String16, String16>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<String16, String16>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<String16, String16>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_String16___tree_const_iterator_String16_d93e(
        this: *mut Self,
        __hint: __tree_const_iterator_String16_d93e,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const String16,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<String16, __Cr___tree_node_c55ed<String16, String16>>(
            __hint,
            __tree_const_iterator_String16_d93e::__Cr_new_T_f762f(Self::end::<
                __Cr___tree_node_c55ed<String16, String16>,
            >(this)),
        ) || (*Self::__Cr_value_comp_675a7(this))
            .call_String16_ref(__v, __tree_const_iterator_String16_d93e::__Cr_op_deref_const_5e1ef(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<String16, __Cr___tree_node_c55ed<String16, String16>>(
                prior,
                __tree_const_iterator_String16_d93e::__Cr_new_T_f762f(Self::begin::<
                    __Cr___tree_node_c55ed<String16, String16>,
                >(this)),
            ) || {
                let this_1 = Self::__Cr_value_comp_675a7(this) as *const __Cr_less_755af<String16>;
                let a_2 = __tree_const_iterator_String16_d93e::__Cr_op_deref_const_5e1ef(
                    __tree_const_iterator_String16_d93e::op_dec(&raw mut prior),
                );
                (*this_1).call_String16_ref(a_2, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_, &raw mut (*__hint.__ptr_).__left_
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __Cr___tree_node_c55ed<String16, String16>>(prior.__ptr_)).base.__right_);
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_String16(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this))
            .call_String16_ref(__tree_const_iterator_String16_d93e::__Cr_op_deref_const_5e1ef(&raw const __hint), __v)
        {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<String16, __Cr___tree_node_c55ed<String16, String16>>(__hint, 1);
            if __Cr_op_eq_T_T_750d1::<String16, __Cr___tree_node_c55ed<String16, String16>>(
                next,
                __tree_const_iterator_String16_d93e::__Cr_new_T_f762f(Self::end::<
                    __Cr___tree_node_c55ed<String16, String16>,
                >(this)),
            ) || (*Self::__Cr_value_comp_675a7(this))
                .call_String16_ref(__v, __tree_const_iterator_String16_d93e::__Cr_op_deref_const_5e1ef(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_String16_d93e::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __Cr___tree_node_c55ed<String16, String16>,
                        >(__hint.__ptr_))
                        .base
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_String16(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }

    pub unsafe fn __construct_node_String16_ref(this: *mut Self, __args: *const String16) -> unique_ptr_0150 {
        let na = Self::__node_alloc::<allocator___tree_node_String16_void_ptr>(this);
        let mut h = unique_ptr_0150::new_T_T_176(
            allocator_traits::<allocator___tree_node_String16_void_ptr>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator___tree_node_String16_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_65d8(unique_ptr_0150::op_deref(&raw const h), *na, __args);
        (*unique_ptr_0150::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f569 {
    #[inline]
    pub unsafe fn __emplace_unique_const_MemoryChunk_ptr(
        this: *mut Self,
        __args: *mut *const MemoryChunk,
    ) -> pair<__tree_iterator_c11e, bool> {
        __try_key_extraction_b5c3(
            __tree_f569___emplace_unique_const_MemoryChunk_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f569___emplace_unique_const_MemoryChunk_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_const_MemoryChunk_ptr(
        this: *const Self,
        __v: *const *const MemoryChunk,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_9d4a::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_9d4a::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<*const MemoryChunk, *const MemoryChunk>::__get_value(rt_),
            );
            if __lazy_compare_result_16d7::__Cr___less_const_d9773(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                >((*rt_).base.base.__left_);
            } else if __lazy_compare_result_16d7::__Cr___greater_const_b700b(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                >((*rt_).base.__right_);
            } else {
                return if !(*rt_).base.__right_.is_null() {
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(__tree_min((*rt_).base.__right_))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_const_MemoryChunk_ptr(
        this: *const Self,
        __v: *const *const MemoryChunk,
    ) -> __tree_const_iterator_5034 {
        __tree_const_iterator_5034::__Cr_new_T_f762f(
            __tree_iterator_c11e::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
                Self::__lower_upper_bound_unique_impl_0_const_MemoryChunk_ptr(this, __v),
            ),
        )
    }
}

impl __tree_3e43 {
    #[inline]
    pub unsafe fn __emplace_unique_const_AstModuleRequest_ptr(
        this: *mut Self,
        __args: *mut *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> pair<__tree_iterator_6e90, bool> {
        __try_key_extraction_94f0(
            __tree_3e43___emplace_unique_const_AstModuleRequest_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_3e43___emplace_unique_const_AstModuleRequest_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_const_AstModuleRequest_ptr(
        this: *mut Self,
        __v: *const *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<
                *const SourceTextModuleDescriptor_AstModuleRequest,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            SourceTextModuleDescriptor_ModuleRequestComparer,
            *const SourceTextModuleDescriptor_AstModuleRequest,
        >::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<
                SourceTextModuleDescriptor_ModuleRequestComparer,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<
                    *const SourceTextModuleDescriptor_AstModuleRequest,
                    *const SourceTextModuleDescriptor_AstModuleRequest,
                >::__get_value(nd),
            );
            if __lazy_compare_result::<
                SourceTextModuleDescriptor_ModuleRequestComparer,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >::__Cr___less_const_91bfc(&raw const comp_res)
            {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                *const SourceTextModuleDescriptor_AstModuleRequest,
                                *const SourceTextModuleDescriptor_AstModuleRequest,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                    >,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<
                SourceTextModuleDescriptor_ModuleRequestComparer,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >::__Cr___greater_const_819cf(&raw const comp_res)
            {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                *const SourceTextModuleDescriptor_AstModuleRequest,
                                *const SourceTextModuleDescriptor_AstModuleRequest,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                    >,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const SourceTextModuleDescriptor_AstModuleRequest, *const SourceTextModuleDescriptor_AstModuleRequest>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_const_Block_ptr_46e2 {
    #[inline]
    pub unsafe fn __emplace_unique_Block_ptr_ref(
        this: *mut Self,
        __args: *const *const crate::src::compiler::turboshaft::graph::Block,
    ) -> pair<__tree_iterator_const_Block_ptr_731e, bool> {
        __try_key_extraction_const_Block_ptr_4f08(
            __tree_const_Block_ptr_46e2___emplace_unique_Block_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_const_Block_ptr_46e2___emplace_unique_Block_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_const_Block_ptr(
        this: *mut Self,
        __key: *const *const crate::src::compiler::turboshaft::graph::Block,
    ) -> __tree_iterator_const_Block_ptr_731e {
        let mut parts = Self::__find_equal_const_Block_ptr(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<
                    *const crate::src::compiler::turboshaft::graph::Block,
                    *const crate::src::compiler::turboshaft::graph::Block,
                >,
            >(this);
        }
        __tree_iterator_const_Block_ptr_731e::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<
                *const crate::src::compiler::turboshaft::graph::Block,
                *const crate::src::compiler::turboshaft::graph::Block,
            >,
        >(*match_))
    }

    pub unsafe fn __find_equal_const_Block_ptr(
        this: *mut Self,
        __v: *const *const crate::src::compiler::turboshaft::graph::Block,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<
                *const crate::src::compiler::turboshaft::graph::Block,
                *const crate::src::compiler::turboshaft::graph::Block,
            >,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            LoopFinder_BlockCmp,
            *const crate::src::compiler::turboshaft::graph::Block,
        >::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<
                LoopFinder_BlockCmp,
                *const crate::src::compiler::turboshaft::graph::Block,
            >::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<
                    *const crate::src::compiler::turboshaft::graph::Block,
                    *const crate::src::compiler::turboshaft::graph::Block,
                >::__get_value(nd),
            );
            if __lazy_compare_result::<LoopFinder_BlockCmp, *const crate::src::compiler::turboshaft::graph::Block>::__Cr___less_const_18ee9(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const crate::src::compiler::turboshaft::graph::Block, *const crate::src::compiler::turboshaft::graph::Block>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*const crate::src::compiler::turboshaft::graph::Block, *const crate::src::compiler::turboshaft::graph::Block>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<LoopFinder_BlockCmp, *const crate::src::compiler::turboshaft::graph::Block>::__Cr___greater_const_5dd90(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const crate::src::compiler::turboshaft::graph::Block, *const crate::src::compiler::turboshaft::graph::Block>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*const crate::src::compiler::turboshaft::graph::Block, *const crate::src::compiler::turboshaft::graph::Block>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*const crate::src::compiler::turboshaft::graph::Block, *const crate::src::compiler::turboshaft::graph::Block>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref(
        this: *mut Self,
        __args: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_ecd18(
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Builtin_ref(
        this: *mut Self,
        __args: *mut Builtin,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        __try_key_extraction_Builtin_Lambda_86dd(
            __tree_Builtin_262a___emplace_unique_Builtin_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_Builtin_262a___emplace_unique_Builtin_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_i32_4dcd {
        let mut parts = Self::__Cr___find_equal_i32_i32_ref_1944_48fc2(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_51565<i32>>(this);
        }
        __tree_iterator_i32_4dcd::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(*match_))
    }

    pub unsafe fn __Cr___find_equal_i32_i32_ref_1944_48fc2(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<i32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_i32_i32::call_i32_ref(
                *__v,
                *<__Cr___tree_node_51565<i32>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_Builtin(
        this: *mut Self,
        __v: *const Builtin,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<i32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<Builtin>(*Self::__Cr_value_comp_675a7(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, Builtin>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, Builtin>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<i32>>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, Builtin>::__Cr___less_const_1a33e(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, Builtin>::__Cr___greater_const_d3701(&raw const comp_res)
            {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_Builtin(this: *const Self, __k: *const Builtin) -> usize {
        let mut rt_ = Self::__root::<__Cr___tree_node_51565<i32>>(this);
        let comp = __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin::call(
                &raw const comp,
                __k,
                <__Cr___tree_node_51565<i32>>::__get_value(rt_),
            );
            if __lazy_compare_result_less_Builtin_Builtin_Builtin::__Cr___less_const_2e6f0(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*rt_).base.__left_);
            } else if __lazy_compare_result_less_Builtin_Builtin_Builtin::__Cr___greater_const_eafd1(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_i32_ref_i32_ref_1076_4975f(
        this: *mut Self,
        __args: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_93970(
            __tree_i32_less_i32_ZoneIntAllocator___emplace_unique_i32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i32_less_i32_ZoneIntAllocator___emplace_unique_i32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __count_unique_i32(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<__Cr___tree_node_51565<i32>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_i32_i32_i32::call_i32_ref(
                *__k,
                *<__Cr___tree_node_51565<i32>>::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i32>,
                >((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_9077 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __args: *mut pair<*const i8, *const i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_const_string_66a2(
            __tree_9077___emplace_unique_pair_const_i8_ptr_const_i8_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_9077___emplace_unique_pair_const_i8_ptr_const_i8_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __construct: __tree_9077___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        if __src.is_null() {
            return std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >();
        }
        let mut new_node = __tree_9077___copy_construct_tree_Lambda::call_pair_const_string_const_string_ref(&raw const __construct, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__src));
        let _new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_82cb::new_T_T_176(
            Self::__construct_from_tree_Lambda(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_9077___tree_deleter::new(this as *mut allocator_37d1),
        );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = __Cr_unique_ptr_8b37_18b37::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(unique_ptr_82cb::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_1f21_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        Self::__construct_from_tree_Lambda(
            this,
            __src,
            __tree_9077___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn ctor___tree_9077_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator_37d1>::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator_37d1,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node_1f21_ptr(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(__t),
        ));
        (*Self::__root::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(this))
        .base
        .__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __construct_node_ae59(
        this: *mut Self,
        __args: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_8b37_18b37 {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_8b37_18b37::new_T_T_176(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_43_8b96b(__Cr_unique_ptr_8b37_18b37::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_8b37_18b37::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __args: *mut pair<*const i8, *const i8>,
    ) -> __Cr_unique_ptr_8b37_18b37 {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_8b37_18b37::new_T_T_176(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_df40(__Cr_unique_ptr_8b37_18b37::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_8b37_18b37::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f258 {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> pair<__tree_iterator_6932, bool> {
        __try_key_extraction_const_u8_ptr_5219(
            __tree_f258___emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f258___emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_const_u8_ptr(
        this: *const Self,
        __v: *const *const u8,
    ) -> __tree_const_iterator_bc52 {
        __tree_const_iterator_bc52::__Cr_new_T_f762f(
            __tree_iterator_6932::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
                Self::__lower_upper_bound_unique_impl(this, __v),
            ),
        )
    }

    pub unsafe fn __find_equal_a7e1(
        this: *mut Self,
        __v: *const pair<*const u8, *mut PageMemoryRegion>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_b1f7>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<*const u8, *mut PageMemoryRegion>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_972b::__Cr_new_T_ce5c9(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_972b::__Cr_call_T_T_const_e64d1(
                &raw const comp,
                __v,
                __tree_node_b1f7::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, *const u8>::__Cr___less_const_ed29d(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b1f7,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b1f7>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, *const u8>::__Cr___greater_const_aca41(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b1f7,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b1f7>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b1f7, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_u8_ptr_PageMemoryRegion_ptr_ref(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> unique_ptr_ddfa {
        let na = Self::__node_alloc::<allocator<__tree_node_b1f7>>(this);
        let mut h = unique_ptr_ddfa::new_T_T_176(
            allocator_traits::<allocator<__tree_node_b1f7>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_b1f7>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_07ae(unique_ptr_ddfa::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_ddfa::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __erase_unique_const_u8_ptr(this: *mut Self, __k: *const *const u8) -> usize {
        let i = Self::__Cr_find_T_1259_24ba7(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<*const u8, *mut PageMemoryRegion>, __tree_node_b1f7>(
            i,
            Self::end::<__tree_node_b1f7>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node_b1f7>(this, __tree_const_iterator_bc52::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_c15b {
    #[inline]
    pub unsafe fn __emplace_unique_1945(
        this: *mut Self,
        __args: *mut pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    ) -> pair<__tree_iterator_f7aa, bool> {
        __try_key_extraction_b359(
            __tree_c15b___emplace_unique_1945_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c15b___emplace_unique_1945_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __Cr___find_equal_const_AstRawString_ptr_AstRawString_ptr_ref_1944_21de6(
        this: *mut Self,
        __v: *const *const AstRawString,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_c9a1>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<
            *const AstRawString,
            *const SourceTextModuleDescriptor_Entry,
        >(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_e446::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_e446::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_c9a1::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, *const AstRawString>::__Cr___less_const_ed29d(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_c9a1,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c9a1>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, *const AstRawString>::__Cr___greater_const_aca41(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_c9a1,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c9a1>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c9a1, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_a9f2 {
    #[inline]
    pub unsafe fn __emplace_unique_989c(
        this: *mut Self,
        __args: *const *const AstRawString,
        __args_2: *mut *const SourceTextModuleDescriptor_Entry,
    ) -> pair<__tree_iterator_f7aa, bool> {
        __try_key_extraction_b96c(
            __tree_a9f2___emplace_unique_989c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a9f2___emplace_unique_989c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl __tree_6a1b {
    #[inline]
    pub unsafe fn __emplace_unique_a182(this: *mut Self, __args: *mut pair_e2bc) -> pair<__tree_iterator_e799, bool> {
        __try_key_extraction_ec1a(
            __tree_6a1b___emplace_unique_a182_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6a1b___emplace_unique_a182_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __Cr___find_equal_const_AstRawString_ptr_AstRawString_ptr_ref_1944_a5e5e(
        this: *mut Self,
        __v: *const *const AstRawString,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_a615::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_a615::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<__value_type_9c3c, pair_e2bc>::__get_value(nd),
            );
            if __lazy_compare_result::<ImportAttributesKeyComparer, *const AstRawString>::__Cr___less_const_45448(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<ImportAttributesKeyComparer, *const AstRawString>::__Cr___greater_const_e7692(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_b5e7 {
    #[inline]
    pub unsafe fn __emplace_unique_248c(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> pair<__tree_iterator_d174, bool> {
        __try_key_extraction_ab72(
            __tree_b5e7___emplace_unique_248c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b5e7___emplace_unique_248c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __find_leaf_high_pair_const_AstRawString_ptr_Entry_ptr_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__tree_node_a337>(this);
        if !nd.is_null() {
            loop {
                if __map_value_compare_c6e9::call_pair_const_AstRawString_ptr_Entry_ptr_ref_pair_(
                    Self::value_comp(this),
                    *__v,
                    *__tree_node_a337::__get_value(nd),
                ) {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                            (*nd).base.base.__left_,
                        );
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_a337,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                        (*nd).base.__right_,
                    );
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_a337,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __emplace_multi_7c04(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> __tree_iterator_d174 {
        let mut h = Self::__Cr___construct_node_T_T_2042_8aed1(this, __args, __args_2);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child = Self::__find_leaf_high_pair_const_AstRawString_ptr_Entry_ptr_ref(
            this,
            &raw mut parent,
            __tree_node_a337::__get_value(unique_ptr_28d4::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_node_base_void_ptr>(
                unique_ptr_28d4::__Cr_get_const_01239(&raw const h),
            ),
        );
        __tree_iterator_d174::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<__tree_node_a337>(
            unique_ptr_28d4::release(&raw mut h),
        ))
    }
}

impl __tree_dd37 {
    #[inline]
    pub unsafe fn __emplace_unique_void_ptr_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *mut *const rt::c_void,
        __args_2: *mut *mut rt::c_void,
    ) -> pair<__tree_iterator_5588, bool> {
        __try_key_extraction_void_ptr_ptr_313e(
            __tree_dd37___emplace_unique_void_ptr_ptr_ref_mutrtcvoid_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_dd37___emplace_unique_void_ptr_ptr_ref_mutrtcvoid_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_void_ptr_ptr(
        this: *const Self,
        __v: *const *mut *const rt::c_void,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node_a66a>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_eeff::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_eeff::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_a66a::__get_value(rt_),
            );
            if __lazy_compare_result_7659::__Cr___less_const_0d09f(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_a66a,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a66a>(
                    (*rt_).base.base.__left_,
                );
            } else if __lazy_compare_result_7659::__Cr___greater_const_05def(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a66a>(
                    (*rt_).base.__right_,
                );
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_a66a,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_void_ptr_ptr(
        this: *mut Self,
        __v: *const *mut *const rt::c_void,
    ) -> __tree_iterator_5588 {
        __tree_iterator_5588::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_void_ptr_ptr(this, __v),
        )
    }

    pub unsafe fn __construct_node_void_ptr_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const rt::c_void,
        __args_2: *mut *mut rt::c_void,
    ) -> unique_ptr_500e {
        let na = Self::__node_alloc::<allocator<__tree_node_a66a>>(this);
        let mut h = unique_ptr_500e::new_T_T_176(
            allocator_traits::<allocator<__tree_node_a66a>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_a66a>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_3263(unique_ptr_500e::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_500e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_8929 {
    #[inline]
    pub unsafe fn __emplace_unique_358e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const f64>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3062, bool> {
        __try_key_extraction_f64_Lambda_0f1d(
            __tree_8929___emplace_unique_358e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_8929___emplace_unique_358e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn find_f64(this: *mut Self, __key: *const f64) -> __tree_iterator_3062 {
        let mut parts = Self::__find_equal_f64(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node___value_type_f64_u32_void_ptr>(this);
        }
        __tree_iterator_3062::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_f64_u32_void_ptr,
        >(*match_))
    }

    pub unsafe fn __find_equal_f64(
        this: *mut Self,
        __v: *const f64,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node___value_type_f64_u32_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<f64, u32>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_c61e::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_c61e::call_f64_ref(
                &raw const comp,
                *__v,
                *__tree_node___value_type_f64_u32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_f64_u32_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_f64_u32_void_ptr,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_f64_u32_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_f64_u32_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node___value_type_f64_u32_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_1444 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_OsrScopeState_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> pair<__tree_iterator_f0f7, bool> {
        __try_key_extraction_i32_Lambda_0d3e(
            __tree_1444___emplace_unique_i32_ref_OsrScopeState_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_1444___emplace_unique_i32_ref_OsrScopeState_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_i32_ref_OsrScopeState_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> __Cr_unique_ptr_017f_9017f {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_017f_9017f::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_53ab>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_53ab>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4b92(__Cr_unique_ptr_017f_9017f::op_deref(&raw const h), na, *__args, __args_2);
        (*__Cr_unique_ptr_017f_9017f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_44c8 {
    #[inline]
    pub unsafe fn __emplace_unique_f8c4(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_50e4, bool> {
        __try_key_extraction_i32_Lambda_074d(
            __tree_44c8___emplace_unique_f8c4_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_44c8___emplace_unique_f8c4_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_0da2(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_a31d {
        let na = Self::__node_alloc::<allocator<__tree_node_cc8f>>(this);
        let mut h = unique_ptr_a31d::new_T_T_176(
            allocator_traits::<allocator<__tree_node_cc8f>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_cc8f>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_cd8c(unique_ptr_a31d::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_a31d::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_6f8fc(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_81681(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<i32, Stack_Segment>, __tree_node_cc8f>(
            i,
            Self::end::<__tree_node_cc8f>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node_cc8f>(this, __tree_const_iterator_593e::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __emplace_unique_9a3a(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_787e(
            __tree_b4ae___emplace_unique_9a3a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_9a3a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_i32(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_8186::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_8186::__Cr_call_i32_ref_T_const_efca1(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).__right_);
            } else {
                return if !(*rt_).__right_.is_null() {
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(__tree_min((*rt_).__right_))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_i32(this: *mut Self, __v: *const i32) -> __tree_iterator_730f {
        __tree_iterator_730f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_i32(this, __v),
        )
    }

    pub unsafe fn __construct_node_84a5(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*mut i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_cba8 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_i32_i32_void_ptr>>(this);
        let mut h = unique_ptr_cba8::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_aaf1(unique_ptr_cba8::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_i32_ref(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_2e41(
            __Cr___tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078_790c6 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090_eeab6 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_7d92(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_ec6b(
            __tree_6390___emplace_unique_7d92_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6390___emplace_unique_7d92_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_04bb(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_000d(
            __tree_6390___emplace_unique_04bb_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6390___emplace_unique_04bb_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_2648(
            __tree_6390___emplace_unique_pair_const_i32_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6390___emplace_unique_pair_const_i32_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_i32(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_Lambda_u32_ref_i32(
            __tree_6390___emplace_unique_u32_ref_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6390___emplace_unique_u32_ref_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_i32(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_8186::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_8186::__Cr_call_i32_ref_T_const_efca1(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).__right_);
            } else {
                return if !(*rt_).__right_.is_null() {
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(__tree_min((*rt_).__right_))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_i32(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_8186::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_8186::__Cr_call_i32_ref_T_const_efca1(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*rt_).__right_);
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_i32(this: *mut Self, __v: *const i32) -> __tree_iterator_730f {
        __tree_iterator_730f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_i32(this, __v),
        )
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_i32_const(this: *const Self, __v: *const i32) -> __tree_const_iterator_5da7 {
        __tree_const_iterator_5da7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_i32(this, __v),
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_i32(this: *mut Self, __v: *const i32) -> __tree_iterator_730f {
        __tree_iterator_730f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_i32(this, __v),
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_i32_const(this: *const Self, __v: *const i32) -> __tree_const_iterator_5da7 {
        __tree_const_iterator_5da7::__Cr_new_T_f762f(
            __tree_iterator_730f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
                Self::__lower_upper_bound_unique_impl_0_i32(this, __v),
            ),
        )
    }

    pub unsafe fn __find_equal_pair_const_i32_i32(
        this: *mut Self,
        __v: *const pair<i32, i32>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<i32, i32>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_4840::__Cr_new_T_3e86d(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_4840::call_pair_const_i32_i32_ref(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_i32_i32_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_i32_i32_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_i32_i32_void_ptr,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node___value_type_i32_i32_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_i32_ref_i32_ref(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut i32,
    ) -> unique_ptr_1328 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_f3f93(
                na, 1,
            ),
            __tree_node_destructor::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_T_43_41f59::<
            i32,
            i32,
            *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
            ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
        >(unique_ptr_1328::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_aa08(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_1328 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_f3f93(
                na, 1,
            ),
            __tree_node_destructor::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_a74bf::<
            i32,
            *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
            ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
        >(unique_ptr_1328::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_fcd9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> unique_ptr_1328 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_f3f93(
                na, 1,
            ),
            __tree_node_destructor::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at___tree_node___value_type_i32_i32_void_ptr_ptr::<
            *mut ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
            ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>,
        >(unique_ptr_1328::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_u32_ref_i32(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut i32,
    ) -> unique_ptr_1328 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_f3f93(
                na, 1,
            ),
            __tree_node_destructor::<ZoneAllocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2886(unique_ptr_1328::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_42da {
    #[inline]
    pub unsafe fn __emplace_unique_8661(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d90d, bool> {
        __try_key_extraction_i32_Lambda_b571(
            __tree_42da___emplace_unique_8661_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_42da___emplace_unique_8661_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_726a(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*mut i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_375e {
        let na = Self::__node_alloc::<allocator_e916>(this);
        let mut h = unique_ptr_375e::new_T_T_176(
            allocator_traits::<allocator_e916>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_e916>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2915(unique_ptr_375e::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_375e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_108d {
    #[inline]
    pub unsafe fn __emplace_unique_7a85(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f3ff, bool> {
        __try_key_extraction_i32_Lambda_ca67(
            __tree_108d___emplace_unique_7a85_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_108d___emplace_unique_7a85_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_37cf(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_4346 {
        let na = Self::__node_alloc::<allocator<__tree_node_f713>>(this);
        let mut h = unique_ptr_4346::new_T_T_176(
            allocator_traits::<allocator<__tree_node_f713>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_f713>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6783(unique_ptr_4346::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_4346::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_bd99 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_BasicBlock_ptr(
        this: *mut Self,
        __args: *mut pair<i32, *mut BasicBlock>,
    ) -> pair<__tree_iterator_423b, bool> {
        __try_key_extraction_i32_Lambda_3f6c(
            __tree_bd99___emplace_unique_pair_const_i32_BasicBlock_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_bd99___emplace_unique_pair_const_i32_BasicBlock_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_e626 {
    #[inline]
    pub unsafe fn __emplace_unique_7764(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d127, bool> {
        __try_key_extraction_i32_Lambda_191d(
            __tree_e626___emplace_unique_7764_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e626___emplace_unique_7764_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_i32_ref_const_1267_55bd4(
        this: *const Self,
        __key: *const i32,
    ) -> __tree_const_iterator_f790 {
        let mut parts = Self::__Cr___find_equal_i32_i32_ref_const_1437_333dd(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_f790::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_3004,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i32_i32_ref_const_1437_333dd(
        this: *const Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_i32_ref_1944_b03a5(this as *mut Self, __v)
    }
}

impl __tree_e423 {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_395c(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair<__tree_iterator_acd4, bool> {
        __try_key_extraction_i32_Lambda_31bd(
            __tree_e423___emplace_unique_i32_ref_395c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e423___emplace_unique_i32_ref_395c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_28a3(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair<__tree_iterator_acd4, bool> {
        __try_key_extraction_i32_Lambda_749f(
            __tree_e423___emplace_unique_i32_ref_28a3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e423___emplace_unique_i32_ref_28a3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_i32_ref_const_1267_66ea8(
        this: *const Self,
        __key: *const i32,
    ) -> __tree_const_iterator_58f6 {
        let mut parts = Self::__Cr___find_equal_i32_i32_ref_const_1437_705c0(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_58f6::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i32_i32_ref_const_1437_705c0(
        this: *const Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_i32_ref_1944_44631(this as *mut Self, __v)
    }

    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_e4031(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_i32_216e,
            __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
        >(i, Self::end::<__Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>>(this))
        {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_58f6::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_fa61 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_PhiMapValue_ptr(
        this: *mut Self,
        __args: *mut pair<i32, *mut RegisterAllocationData_PhiMapValue>,
    ) -> pair<__tree_iterator_4bc5, bool> {
        __try_key_extraction_i32_Lambda_822b(
            __tree_fa61___emplace_unique_pair_i32_PhiMapValue_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_fa61___emplace_unique_pair_i32_PhiMapValue_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_25a5 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_ContextScopeInfo(
        this: *mut Self,
        __args: *mut pair<i32, ContextScopeInfo>,
    ) -> pair<__tree_iterator_a6cd, bool> {
        __try_key_extraction_i32_Lambda_a030(
            __tree_25a5___emplace_unique_pair_const_i32_ContextScopeInfo_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_25a5___emplace_unique_pair_const_i32_ContextScopeInfo_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_d519 {
    #[inline]
    pub unsafe fn __emplace_unique_isize_ref_IntPtrConstant_ptr_ref(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut IntPtrConstant,
    ) -> pair<__tree_iterator_4a4b, bool> {
        __try_key_extraction_isize_Lambda_411a(
            __tree_d519___emplace_unique_isize_ref_IntPtrConstant_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_d519___emplace_unique_isize_ref_IntPtrConstant_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_isize(this: *mut Self, __key: *const isize) -> __tree_iterator_4a4b {
        let mut parts = Self::__find_equal_isize(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_4ae9>(this);
        }
        __tree_iterator_4a4b::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_4ae9,
        >(*match_))
    }

    pub unsafe fn __find_equal_isize(
        this: *mut Self,
        __v: *const isize,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_4ae9>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<isize, *mut IntPtrConstant>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_3676::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_3676::call_isize_ref(
                &raw const comp,
                *__v,
                *__tree_node_4ae9::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4ae9,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4ae9>(
                    (*nd).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4ae9,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4ae9>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4ae9, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_51c6 {
    #[inline]
    pub unsafe fn __emplace_unique_172d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_i32_String16_ref,
        __args_3: *mut __Cr_tuple_39ed7<*mut f64>,
    ) -> pair<__tree_iterator_2192, bool> {
        __try_key_extraction_f40a(
            __tree_51c6___emplace_unique_172d_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_51c6___emplace_unique_172d_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_1a19(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_i32_String16_ref,
        __args_3: *mut __Cr_tuple_39ed7<*mut f64>,
    ) -> unique_ptr_f795 {
        let na = Self::__node_alloc::<allocator_c2e5>(this);
        let mut h = unique_ptr_f795::new_T_T_176(
            allocator_traits::<allocator_c2e5>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_c2e5>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_66f3(unique_ptr_f795::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_f795::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_7a55 {
    #[inline]
    pub unsafe fn __emplace_unique_e7e0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_i32_String16_ref,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9e58, bool> {
        __try_key_extraction_b998(
            __tree_7a55___emplace_unique_e7e0_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_7a55___emplace_unique_e7e0_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __Cr_clear_f9f1f(this: *mut Self) {
        Self::__Cr_destroy_T_1cb9b(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>>(
                this,
            ),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_ef2b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_i32_String16_ref,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_905f_f905f {
        let na = Self::__node_alloc::<allocator_55cf>(this);
        let mut h = __Cr_unique_ptr_905f_f905f::new_T_T_176(
            allocator_traits::<allocator_55cf>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_55cf>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0a73(__Cr_unique_ptr_905f_f905f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_905f_f905f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_3d9c {
    #[inline]
    pub unsafe fn __emplace_unique_pair_pair_isize_isize_i32(
        this: *mut Self,
        __args: *mut pair_const_pair_isize_isize_i32,
    ) -> pair<__tree_iterator_470e, bool> {
        __try_key_extraction_pair_isize_isize_c1db(
            __tree_3d9c___emplace_unique_pair_pair_isize_isize_i32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_3d9c___emplace_unique_pair_pair_isize_isize_i32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_pair_isize_isize(this: *mut Self, __key: *const pair<isize, isize>) -> __tree_iterator_470e {
        let mut parts = Self::__find_equal_pair_isize_isize(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
            >(this);
        }
        __tree_iterator_470e::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn find_pair_isize_isize_const(
        this: *const Self,
        __key: *const pair<isize, isize>,
    ) -> __tree_const_iterator_4e56 {
        let mut parts = Self::__find_equal_pair_isize_isize_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<
                __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
            >(this);
        }
        __tree_const_iterator_4e56::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_pair_isize_isize_const(
        this: *const Self,
        __v: *const pair<isize, isize>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_pair_isize_isize(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_pair_isize_isize(
        this: *mut Self,
        __v: *const pair<isize, isize>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<pair<isize, isize>, i32>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_44c5::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_44c5::call_pair_isize_isize_ref(&raw const comp, *__v, __Cr___tree_node_c55ed::<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __erase_unique_pair_isize_isize(this: *mut Self, __k: *const pair<isize, isize>) -> usize {
        let i = Self::find_pair_isize_isize(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_pair_isize_isize_i32,
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(
            i,
            Self::end::<__Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>>(
                this,
            ),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(this, __tree_const_iterator_4e56::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_c9f0 {
    #[inline]
    pub unsafe fn __emplace_unique_6016(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_pair_usize_usize_ref_ad768,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2d6, bool> {
        __try_key_extraction_pair_usize_usize_e1fb(
            __tree_c9f0___emplace_unique_6016_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c9f0___emplace_unique_6016_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_6b7a(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_pair_usize_usize_ref_de7e6,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2d6, bool> {
        __try_key_extraction_pair_usize_usize_a610(
            __tree_c9f0___emplace_unique_6b7a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c9f0___emplace_unique_6b7a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn find_pair_usize_usize(this: *mut Self, __key: *const pair<usize, usize>) -> __tree_iterator_a2d6 {
        let mut parts = Self::__find_equal_pair_usize_usize_ref(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
            >(this);
        }
        __tree_iterator_a2d6::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(*match_))
    }

    pub unsafe fn __construct_node_4615(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_pair_usize_usize_ref_de7e6,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_047b {
        let na = Self::__node_alloc::<allocator_9b4d>(this);
        let mut h = unique_ptr_047b::new_T_T_176(
            allocator_traits::<allocator_9b4d>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_9b4d>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5980(unique_ptr_047b::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_047b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __erase_unique_pair_usize_usize(this: *mut Self, __k: *const pair<usize, usize>) -> usize {
        let i = Self::find_pair_usize_usize(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_pair_usize_usize_u32,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(
            i,
            Self::end::<__Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>>(
                this,
            ),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(this, __tree_const_iterator_0942::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_41f9 {
    #[inline]
    pub unsafe fn __emplace_unique_a1c7(this: *mut Self, __args: *mut pair_fa6c) -> pair<__tree_iterator_a2d3, bool> {
        __try_key_extraction_ba97(
            __tree_41f9___emplace_unique_a1c7_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_41f9___emplace_unique_a1c7_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_b9d0(
        this: *mut Self,
        __v: *const pair<*mut ParallelMove, InstructionOperand>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_7e64::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_7e64::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<__value_type_5775, pair_fa6c>::__get_value(nd),
            );
            if __lazy_compare_result_8fee::__Cr___less_const_ead62(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_8fee::__Cr___greater_const_3885b(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_d895 {
    #[inline]
    pub unsafe fn __emplace_unique_5db1(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_fd13, bool> {
        __try_key_extraction_string_Lambda_a5df(
            __tree_d895___emplace_unique_5db1_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_d895___emplace_unique_5db1_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_0680(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_426b {
        let na = Self::__node_alloc::<allocator_ce6d>(this);
        let mut h = unique_ptr_426b::new_T_T_176(
            allocator_traits::<allocator_ce6d>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ce6d>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4866(unique_ptr_426b::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_426b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_82d09(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_ac15(
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_string(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_f5d0(
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value_6a8a(
        __lhs: *mut pair_const_string_const_string,
        __rhs: *const pair_const_string_const_string,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*__lhs).second, &raw const (*__rhs).second);
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_0d381(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __construct: __tree_2d39___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        if __src.is_null() {
            return std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >();
        }
        let mut new_node = __tree_2d39___copy_construct_tree_Lambda::__Cr_call_pair_const_string_string_ref_const_04c9c(&raw const __construct, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__src));
        let _new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_adb2::new_T_T_176(
            Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_0d381(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_2d39___tree_deleter::new(this as *mut allocator_37d1),
        );
        let _left = rt::guard(&raw mut left);
        let right = Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_0d381(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = __Cr_unique_ptr_473f_6473f::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(unique_ptr_adb2::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __Cr___copy_construct_tree___tree_node_7f6d_ptr_0ddfb(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        Self::__Cr___construct_from_tree_Lambda___tree_node_7f6d_ptr_Lambda_1553_0d381(
            this,
            __src,
            __tree_2d39___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __assign: __tree_2d39___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_2d39___copy_assign_tree_Lambda_1657,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        if __src.is_null() {
            Self::__Cr_destroy_T_f5061(this, __dest);
            return std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >();
        }
        __tree_2d39___copy_assign_tree_Lambda_1656::call_pair_const_string_string_ref(&raw const __assign, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__dest), __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__src));
        (*__dest).base.__is_black_ = (*__src).base.__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.base.__left_.is_null() {
            (*__dest).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__dest).base.base.__left_),
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.base.__left_),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*__src).base.base.__left_.is_null() {
            let new_left = __tree_2d39___copy_assign_tree_Lambda_1657::call___tree_node_7f6d_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.base.__left_),
            );
            (*__dest).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(new_left);
            (*new_left).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).base.__right_.is_null() {
            (*__dest).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__dest).base.__right_),
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__right_.is_null() {
            let new_right = __tree_2d39___copy_assign_tree_Lambda_1657::call___tree_node_7f6d_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >((*__src).base.__right_),
            );
            (*__dest).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(new_right);
            (*new_right).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree___tree_node_7f6d_ptr(
        this: *mut Self,
        __dest: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        __src: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_2d39___copy_assign_tree_Lambda_1656 { _empty: 0, _of: std::marker::PhantomData },
            __tree_2d39___copy_assign_tree_Lambda_1657 { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn op_assign___tree_2d39_ref(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_string_a718::__Cr_op_assign_T_04567(
            Self::__Cr_value_comp_675a7(this),
            Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(Self::__copy_assign_tree___tree_node_7f6d_ptr(
                this,
                Self::__root::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(this),
                Self::__root::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                __tree_node_base_void_ptr,
            >(Self::__Cr___copy_construct_tree___tree_node_7f6d_ptr_0ddfb(
                this,
                Self::__root::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(__t),
            ));
            if !Self::__root::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(this)
            .is_null()
            {
                (*Self::__root::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(this))
                .base
                .__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__tree_min((*Self::__end_node(this)).__left_))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }

    pub unsafe fn __Cr_ctor___tree_2d39_ref_46500(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator_37d1>::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator_37d1,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            __tree_node_base_void_ptr,
        >(Self::__Cr___copy_construct_tree___tree_node_7f6d_ptr_0ddfb(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(__t),
        ));
        (*Self::__root::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(this))
        .base
        .__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_17cfe(
        this: *mut Self,
        __args: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_43_8b96b(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_b2e94(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ff56(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_string_string(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5518(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __emplace_unique_fe02(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_846b, bool> {
        __try_key_extraction_string_Lambda_f81e(
            __tree_6eee___emplace_unique_332f_Lambda { this_: this, _of: std::marker::PhantomData },
            __tree_6eee___emplace_unique_fe02_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_1e54(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_f3c8 {
        let na = Self::__node_alloc::<allocator_28b7>(this);
        let mut h = unique_ptr_f3c8::new_T_T_176(
            allocator_traits::<allocator_28b7>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_28b7>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c69a(unique_ptr_f3c8::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_f3c8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2817 {
    #[inline]
    pub unsafe fn __emplace_unique_0aa3(
        this: *mut Self,
        __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) -> pair<__tree_iterator_432a, bool> {
        __try_key_extraction_addf(
            __tree_2817___emplace_unique_0aa3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_2817___emplace_unique_0aa3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_955d(
        this: *const Self,
        __key: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> __tree_const_iterator_feec {
        let mut parts = Self::__find_equal_eb93(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_feec::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_73e4,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_eb93(
        this: *const Self,
        __v: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_90c1(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_90c1(
        this: *mut Self,
        __v: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_73e4>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<tuple_SlotKind_i32_const_void_ptr, i32>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_78ea::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_78ea::call_tuple_SlotKind_i32_const_void_ptr_ref(
                &raw const comp,
                __v,
                __tree_node_73e4::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_73e4,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_73e4>(
                    (*nd).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_73e4,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_73e4>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_73e4, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_aed8(
        this: *mut Self,
        __args: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) -> unique_ptr_6601 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_6601::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_73e4>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_73e4>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c4eb(unique_ptr_6601::op_deref(&raw const h), na, __args);
        (*unique_ptr_6601::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_cc9d {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ref_i32(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_c9f6, bool> {
        __try_key_extraction_u8_Lambda_Lambda_u8_ref_i32(
            __tree_cc9d___emplace_unique_u8_ref_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_cc9d___emplace_unique_u8_ref_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_u8(this: *const Self, __key: *const u8) -> __tree_const_iterator_357b {
        let mut parts = Self::__find_equal_u8_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node___value_type_u8_u8_void_ptr>(this);
        }
        __tree_const_iterator_357b::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u8_u8_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_u8_const(
        this: *const Self,
        __v: *const u8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_u8_u8_ref_1944_ebee6(this as *mut Self, __v)
    }

    pub unsafe fn __Cr___find_equal_u8_u8_ref_1944_ebee6(
        this: *mut Self,
        __v: *const u8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node___value_type_u8_u8_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<u8, u8>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_2433::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_2433::call_u8_ref(
                &raw const comp,
                *__v,
                *__tree_node___value_type_u8_u8_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_u8_u8_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_u8_u8_void_ptr,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_u8_u8_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_u8_u8_void_ptr,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node___value_type_u8_u8_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_u8_ref_i32(this: *mut Self, __args: u8, __args_2: i32) -> unique_ptr_e32e {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_u8_u8_void_ptr>>(this);
        let mut h = unique_ptr_e32e::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_u8_u8_void_ptr>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node___value_type_u8_u8_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8ed2(unique_ptr_e32e::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_e32e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a684 {
    #[inline]
    pub unsafe fn __emplace_unique_e5ae(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_398c, bool> {
        __try_key_extraction_u32_Lambda_6506(
            __tree_a684___emplace_unique_e5ae_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a684___emplace_unique_e5ae_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_bool_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut bool,
    ) -> pair<__tree_iterator_398c, bool> {
        __try_key_extraction_u32_Lambda_1b4b(
            __tree_a684___emplace_unique_u32_ref_bool_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a684___emplace_unique_u32_ref_bool_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_283b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_4861 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_4861::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node___value_type_u32_bool_void_ptr>>::__Cr_allocate_T_usize_f3f93(
                na, 1,
            ),
            __tree_node_destructor::<ZoneAllocator<__tree_node___value_type_u32_bool_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8f39(unique_ptr_4861::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4861::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_cf6a {
    #[inline]
    pub unsafe fn __emplace_unique_8064(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_2329, bool> {
        __try_key_extraction_u32_Lambda_ac92(
            __tree_cf6a___emplace_unique_8064_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_cf6a___emplace_unique_8064_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn __emplace_unique_5dc0(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ce59, bool> {
        __try_key_extraction_u32_Lambda_7cbc(
            __tree_32b9___emplace_unique_5dc0_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_32b9___emplace_unique_5dc0_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_u32(
        this: *const Self,
        __v: *const u32,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node___value_type_u32_u32_void_ptr>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_fdb8::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_fdb8::__Cr_call_u32_ref_T_const_d543d(
                &raw const comp,
                *__v,
                *__tree_node___value_type_u32_u32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_u32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_u32_u32_void_ptr,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_u32_u32_void_ptr,
                >((*rt_).__right_);
            } else {
                return if !(*rt_).__right_.is_null() {
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(__tree_min((*rt_).__right_))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_u32_const(this: *const Self, __v: *const u32) -> __tree_const_iterator_6421 {
        __tree_const_iterator_6421::__Cr_new_T_f762f(
            __tree_iterator_ce59::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
                Self::__lower_upper_bound_unique_impl_0_u32(this, __v),
            ),
        )
    }
}

impl __tree_4d58 {
    #[inline]
    pub unsafe fn __emplace_unique_7c99(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5dd4, bool> {
        __try_key_extraction_u32_Lambda_c351(
            __tree_4d58___emplace_unique_7c99_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4d58___emplace_unique_7c99_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_8a1a(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut base_Vector_02473<*mut InliningTree>,
    ) -> pair<__tree_iterator_5dd4, bool> {
        __try_key_extraction_u32_Lambda_50fa(
            __tree_4d58___emplace_unique_u32_ref_8a1a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4d58___emplace_unique_u32_ref_8a1a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_bc93(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_7944 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_7944::new_T_T_176(
            allocator_traits::<ZoneAllocator_7cd5>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator_7cd5>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7343(unique_ptr_7944::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_7944::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f63c {
    #[inline]
    pub unsafe fn __emplace_unique_9fd9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f943, bool> {
        __try_key_extraction_u32_Lambda_f428(
            __tree_f63c___emplace_unique_9fd9_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_f63c___emplace_unique_9fd9_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __Cr___erase_unique_u32_u32_ref_2222_4b473(this: *mut Self, __k: *const u32) -> usize {
        let i = Self::__Cr_find_u32_ref_1259_636b9(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<u32, *mut NodeObservation>, __tree_node_3baf>(
            i,
            Self::end::<__tree_node_3baf>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_d3cd::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_3bfc {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_845d(
        this: *mut Self,
        __args: *const u32,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_d4f2, bool> {
        __try_key_extraction_u32_Lambda_c6d8(
            __tree_3bfc___emplace_unique_u32_ref_845d_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3bfc___emplace_unique_u32_ref_845d_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_2b5d(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_d4f2, bool> {
        __try_key_extraction_u32_Lambda_6bed(
            __tree_3bfc___emplace_unique_u32_ref_2b5d_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3bfc___emplace_unique_u32_ref_2b5d_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_u32_const(this: *const Self, __key: *const u32) -> __tree_const_iterator_3291 {
        let mut parts = Self::__find_equal_u32_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_3291::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_u32_const(
        this: *const Self,
        __v: *const u32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_u32_ref_1944_949e5(this as *mut Self, __v)
    }

    pub unsafe fn __Cr___erase_unique_u32_u32_ref_2222_bd5a9(this: *mut Self, __k: *const u32) -> usize {
        let i = Self::__Cr_find_u32_ref_1259_92b6f(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_u32_f1ab,
            __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
        >(i, Self::end::<__Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>>(this))
        {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_3291::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_f9f2 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_Uint32Constant_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Uint32Constant,
    ) -> pair<__tree_iterator_8364, bool> {
        __try_key_extraction_u32_Lambda_982a(
            __tree_f9f2___emplace_unique_u32_ref_Uint32Constant_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f9f2___emplace_unique_u32_ref_Uint32Constant_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }
}

impl __tree_4e81 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_Zone_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Zone,
    ) -> pair<__tree_iterator_0d40, bool> {
        __try_key_extraction_u32_Lambda_2aa4(
            __tree_4e81___emplace_unique_u32_ref_Zone_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_4e81___emplace_unique_u32_ref_Zone_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_u32_ref_Zone_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Zone,
    ) -> unique_ptr_bd73 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_bd73::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_97ae>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_97ae>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_d2cd(unique_ptr_bd73::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_bd73::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a9e4 {
    #[inline]
    pub unsafe fn __emplace_unique_b5b3(
        this: *mut Self,
        __args: *mut pair_const_usize_0dee,
    ) -> pair<__tree_iterator_2f82, bool> {
        __try_key_extraction_usize_Lambda_f307(
            __tree_a9e4___emplace_unique_b5b3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a9e4___emplace_unique_b5b3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_9eae6(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_810ef(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_usize_f017,
            __Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>,
        >(i, Self::end::<__Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>>(this))
        {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>>(
            this,
            __tree_const_iterator_6d97::__Cr_new_T_f762f(i),
        );
        1
    }
}

impl __tree_0adf {
    #[inline]
    pub unsafe fn __emplace_unique_9f58(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const usize>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e9f8, bool> {
        __try_key_extraction_usize_Lambda_b1a3(
            __tree_0adf___emplace_unique_9f58_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_0adf___emplace_unique_9f58_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_e684 {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> pair<__tree_iterator_8c32, bool> {
        __try_key_extraction_usize_Lambda_1634(
            __tree_e684___emplace_unique_usize_ref_usize_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e684___emplace_unique_usize_ref_usize_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___lower_upper_bound_unique_impl_1_usize_usize_ref_const_1281_e0991(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__tree_node_5714>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_47cc::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_47cc::__Cr_call_usize_ref_T_const_30bf5(
                &raw const comp,
                *__v,
                *__tree_node_5714::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_5714,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5714>(
                    (*rt_).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5714>(
                    (*rt_).base.__right_,
                );
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_5714,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_usize_const(this: *const Self, __v: *const usize) -> __tree_const_iterator_85c9 {
        __tree_const_iterator_85c9::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__Cr___lower_upper_bound_unique_impl_1_usize_usize_ref_const_1281_e0991(this, __v),
        )
    }
}

impl __tree_0e2a {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_usize_RangeStack(
        this: *mut Self,
        __args: *mut pair<usize, AddressToTraceMap_RangeStack>,
    ) -> pair<__tree_iterator_401f, bool> {
        __try_key_extraction_usize_Lambda_5b84(
            __tree_0e2a___emplace_unique_pair_const_usize_RangeStack_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_0e2a___emplace_unique_pair_const_usize_RangeStack_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_a883 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_usize_WasmCodePointer(
        this: *mut Self,
        __args: *mut pair<usize, WasmCodePointer>,
    ) -> pair<__tree_iterator_21be, bool> {
        __try_key_extraction_usize_Lambda_ef6a(
            __tree_a883___emplace_unique_pair_const_usize_WasmCodePointer_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_a883___emplace_unique_pair_const_usize_WasmCodePointer_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_a276 {
    #[inline]
    pub unsafe fn __emplace_unique_76fe(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ba7b, bool> {
        __try_key_extraction_Isolate_ptr_f108(
            __tree_a276___emplace_unique_76fe_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a276___emplace_unique_76fe_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_fdf2(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_9537 {
        let na = Self::__node_alloc::<allocator<__tree_node_adf4>>(this);
        let mut h = unique_ptr_9537::new_T_T_176(
            allocator_traits::<allocator<__tree_node_adf4>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_adf4>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_de99(unique_ptr_9537::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_9537::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_72db {
    #[inline]
    pub unsafe fn __emplace_unique_77b6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Label>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_db61, bool> {
        __try_key_extraction_Label_ptr_Lambda_3318(
            __tree_72db___emplace_unique_77b6_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_72db___emplace_unique_77b6_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn erase___tree_const_iterator_39c5(
        this: *mut Self,
        __p: __tree_const_iterator_39c5,
    ) -> __tree_iterator_db61 {
        let np = __tree_const_iterator_39c5::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_651f>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_651f>>(this);
        allocator_traits::<allocator<__tree_node_651f>>::__Cr_destroy_T_T_372_d0237::<*mut Label, i32>(
            *na,
            __tree_const_iterator_39c5::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut pair<*mut Label, vector_i32>,
        );
        allocator_traits::<allocator<__tree_node_651f>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_10dd {
    #[inline]
    pub unsafe fn __emplace_unique_RootIndex_ref_39aa(
        this: *mut Self,
        __args: *mut RootIndex,
        __args_2: *mut *mut RootConstant,
    ) -> pair<__tree_iterator_7fcd, bool> {
        __try_key_extraction_RootIndex_Lambda_7ba2(
            __tree_10dd___emplace_unique_RootIndex_ref_39aa_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_10dd___emplace_unique_RootIndex_ref_39aa_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_RootIndex(this: *mut Self, __key: *const RootIndex) -> __tree_iterator_7fcd {
        let mut parts = Self::__find_equal_RootIndex(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_44d3>(this);
        }
        __tree_iterator_7fcd::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_44d3,
        >(*match_))
    }

    pub unsafe fn __find_equal_RootIndex(
        this: *mut Self,
        __v: *const RootIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_44d3>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<RootIndex, *mut RootConstant>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_38a7::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_38a7::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_44d3::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, RootIndex>::__Cr___less_const_b0631(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_44d3,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_44d3>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, RootIndex>::__Cr___greater_const_dc465(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_44d3,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_44d3>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_44d3, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_4b89 {
    #[inline]
    pub unsafe fn __emplace_unique_7402(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const Tagged_Smi>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_26cf, bool> {
        __try_key_extraction_Tagged_Smi_ba8a(
            __tree_4b89___emplace_unique_7402_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4b89___emplace_unique_7402_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Tagged_Smi_ref_u32(
        this: *mut Self,
        __args: *mut Tagged_Smi,
        __args_2: *mut u32,
    ) -> pair<__tree_iterator_26cf, bool> {
        __try_key_extraction_Tagged_Smi_64d2(
            __tree_4b89___emplace_unique_Tagged_Smi_ref_u32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4b89___emplace_unique_Tagged_Smi_ref_u32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_Tagged_Smi(this: *mut Self, __key: *const Tagged_Smi) -> __tree_iterator_26cf {
        let mut parts = Self::__find_equal_Tagged_Smi(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_954c>(this);
        }
        __tree_iterator_26cf::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_954c,
        >(*match_))
    }

    pub unsafe fn __find_equal_Tagged_Smi(
        this: *mut Self,
        __v: *const Tagged_Smi,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_954c>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<Tagged_Smi, u32>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_d2a2::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_d2a2::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_954c::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, Tagged_Smi>::__Cr___less_const_a4ff9(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_954c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_954c>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, Tagged_Smi>::__Cr___greater_const_0eb2a(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_954c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_954c>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_954c, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_7884 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_Zone_ptr_usize(
        this: *mut Self,
        __args: *mut pair<*mut Zone, usize>,
    ) -> pair<__tree_iterator_cf5f, bool> {
        __try_key_extraction_Zone_ptr_Lambda_7950(
            __tree_7884___emplace_unique_pair_Zone_ptr_usize_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_7884___emplace_unique_pair_Zone_ptr_usize_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl __tree_3773 {
    #[inline]
    pub unsafe fn __emplace_unique_Block_ptr_ref_0d04(
        this: *mut Self,
        __args: *mut *mut Block,
        __args_2: *mut *mut BlockSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        __try_key_extraction_ZoneObject_ptr_7fe5(
            __tree_3773___emplace_unique_Block_ptr_ref_0d04_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3773___emplace_unique_Block_ptr_ref_0d04_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_3aff(
        this: *mut Self,
        __args: *mut *mut JumpStatement,
        __args_2: *mut *mut JumpStatementSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        __try_key_extraction_ZoneObject_ptr_9ae6(
            __tree_3773___emplace_unique_3aff_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3773___emplace_unique_3aff_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Suspend_ptr_ref_30ca(
        this: *mut Self,
        __args: *mut *mut Suspend,
        __args_2: *mut *mut SuspendSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        __try_key_extraction_ZoneObject_ptr_00c9(
            __tree_3773___emplace_unique_Suspend_ptr_ref_30ca_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_3773___emplace_unique_Suspend_ptr_ref_30ca_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_8a05(
        this: *mut Self,
        __args: *mut *mut SwitchStatement,
        __args_2: *mut *mut SwitchStatementSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        __try_key_extraction_ZoneObject_ptr_d3ab(
            __tree_3773___emplace_unique_8a05_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3773___emplace_unique_8a05_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Throw_ptr_ref_02a7(
        this: *mut Self,
        __args: *mut *mut Throw,
        __args_2: *mut *mut ThrowSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        __try_key_extraction_ZoneObject_ptr_807b(
            __tree_3773___emplace_unique_Throw_ptr_ref_02a7_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3773___emplace_unique_Throw_ptr_ref_02a7_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __find_equal_a4f2(
        this: *mut Self,
        __v: *const pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_3bdf>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<*mut ZoneObject, *mut AstNodeSourceRanges>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5f6a::__Cr_new_T_ce5c9(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_5f6a::__Cr_call_T_T_const_e64d1(
                &raw const comp,
                __v,
                __tree_node_3bdf::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, *mut ZoneObject>::__Cr___less_const_24e5d(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_3bdf,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, *mut ZoneObject>::__Cr___greater_const_653ad(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_3bdf,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_Block_ptr_ref_17f9(
        this: *mut Self,
        __args: *mut *mut Block,
        __args_2: *mut *mut BlockSourceRanges,
    ) -> unique_ptr_5794 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5794::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_3bdf>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_3bdf>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_fb86(unique_ptr_5794::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_5794::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_65dc(
        this: *mut Self,
        __args: *mut *mut JumpStatement,
        __args_2: *mut *mut JumpStatementSourceRanges,
    ) -> unique_ptr_5794 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5794::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_3bdf>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_3bdf>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_a913(unique_ptr_5794::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_5794::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_Suspend_ptr_ref_8dd2(
        this: *mut Self,
        __args: *mut *mut Suspend,
        __args_2: *mut *mut SuspendSourceRanges,
    ) -> unique_ptr_5794 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5794::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_3bdf>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_3bdf>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6807(unique_ptr_5794::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_5794::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_ff9b(
        this: *mut Self,
        __args: *mut *mut SwitchStatement,
        __args_2: *mut *mut SwitchStatementSourceRanges,
    ) -> unique_ptr_5794 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5794::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_3bdf>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_3bdf>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6efc(unique_ptr_5794::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_5794::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_Throw_ptr_ref_48d6(
        this: *mut Self,
        __args: *mut *mut Throw,
        __args_2: *mut *mut ThrowSourceRanges,
    ) -> unique_ptr_5794 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5794::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_3bdf>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_3bdf>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9257(unique_ptr_5794::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_5794::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_44a0 {
    #[inline]
    pub unsafe fn __emplace_unique_MoveKey_ref_Dummy(
        this: *mut Self,
        __args: *mut MoveKey,
        __args_2: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> pair<__tree_iterator_e836, bool> {
        __try_key_extraction_MoveKey_Lambda_af62(
            __tree_44a0___emplace_unique_MoveKey_ref_Dummy_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_44a0___emplace_unique_MoveKey_ref_Dummy_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl __tree_6abb {
    #[inline]
    pub unsafe fn __emplace_unique_MoveKey_ref_i32(
        this: *mut Self,
        __args: *mut MoveKey,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_2e03, bool> {
        __try_key_extraction_MoveKey_Lambda_9353(
            __tree_6abb___emplace_unique_MoveKey_ref_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6abb___emplace_unique_MoveKey_ref_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_MoveKey_ref_i32(
        this: *mut Self,
        __args: *mut MoveKey,
        __args_2: *mut i32,
    ) -> unique_ptr_759b {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_759b::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_5e68>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_5e68>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9085(unique_ptr_759b::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_759b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a94c {
    #[inline]
    pub unsafe fn __emplace_unique_73f9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut BasicBlock>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9571, bool> {
        __try_key_extraction_BasicBlock_ptr_f903(
            __tree_a94c___emplace_unique_73f9_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_a94c___emplace_unique_73f9_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_5517 {
    #[inline]
    pub unsafe fn __emplace_unique_a45e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut CodeAssemblerVariable_Impl>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_6f39, bool> {
        __try_key_extraction_Impl_ptr_Lambda_672b(
            __tree_5517___emplace_unique_a45e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5517___emplace_unique_a45e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_4858 {
    #[inline]
    pub unsafe fn __emplace_unique_39ec(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut CodeAssemblerVariable_Impl>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_bb2d, bool> {
        __try_key_extraction_Impl_ptr_Lambda_3326(
            __tree_4858___emplace_unique_39ec_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4858___emplace_unique_39ec_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_22e9 {
    #[inline]
    pub unsafe fn __emplace_unique_9976(
        this: *mut Self,
        __args: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair<__tree_iterator_02cb, bool> {
        __try_key_extraction_b129(
            __tree_22e9___emplace_unique_9976_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_22e9___emplace_unique_9976_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1746(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const InstructionOperand>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_02cb, bool> {
        __try_key_extraction_48a3(
            __tree_22e9___emplace_unique_1746_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_22e9___emplace_unique_1746_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_cc9b(
        this: *mut Self,
        mut __first: __map_const_iterator<__tree_const_iterator_ad51>,
        __last: __map_const_iterator<__tree_const_iterator_ad51>,
    ) {
        if __Cr_op_eq_T_T_70eaf::<InstructionOperand, *mut Assessment, __tree_node_084e>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_084e>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                    unique_ptr_1716::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_cb3b5(
                            this,
                            __map_const_iterator::<__tree_const_iterator_ad51>::__Cr_op_deref_const_ff0ab(
                                &raw const __first,
                            ),
                        ))
                        .0,
                    ),
                ),
            );
            __map_const_iterator::<__tree_const_iterator_ad51>::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_084e>(
            __tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                Self::__root::<__tree_node_084e>(this),
            )),
        );
        while __Cr_op_ne_T_T_02a41::<InstructionOperand, *mut Assessment, __tree_node_084e>(__first, __last) {
            __try_key_extraction_d147(
                __tree_22e9___insert_range_unique_cc9b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_22e9___insert_range_unique_cc9b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_const_iterator::<__tree_const_iterator_ad51>::__Cr_op_deref_const_ff0ab(&raw const __first),
            );
            __map_const_iterator::<__tree_const_iterator_ad51>::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_InstructionOperand_ref_const_1267_db463(
        this: *const Self,
        __key: *const InstructionOperand,
    ) -> __tree_const_iterator_ad51 {
        let mut parts = Self::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_const_1437_cc36c(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_ad51::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_084e,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_InstructionOperand_InstructionOperand_ref_const_1437_cc36c(
        this: *const Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_InstructionOperand_ref(this as *mut Self, __v)
    }

    pub unsafe fn __Cr___erase_unique_InstructionOperand_InstructionOperand_ref_2222_a210d(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> usize {
        let i = Self::find_InstructionOperand_ref(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<InstructionOperand, *mut Assessment>, __tree_node_084e>(
            i,
            Self::end::<__tree_node_084e>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_ad51::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_60ba {
    #[inline]
    pub unsafe fn __emplace_unique_f79f(
        this: *mut Self,
        __args: *mut pair_const_MapRef_ZoneVector_MapRef,
    ) -> pair<__tree_iterator_41b7, bool> {
        __try_key_extraction_MapRef_Lambda_79cb(
            __tree_60ba___emplace_unique_f79f_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_60ba___emplace_unique_f79f_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_MapRef(
        this: *mut Self,
        __v: *const MapRef,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<MapRef, ZoneVector<MapRef>>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9ef6::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_9ef6::__Cr_call_T_T_const_8a143(&raw const comp, __v, __Cr___tree_node_c55ed::<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>::__get_value(nd));
            if __lazy_compare_result::<__Cr_less_8c751, MapRef>::__Cr___less_const_90703(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_MapRef_ZoneVector_MapRef,
                                pair_const_MapRef_ZoneVector_MapRef,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, MapRef>::__Cr___greater_const_6819d(&raw const comp_res)
            {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_MapRef_ZoneVector_MapRef,
                                pair_const_MapRef_ZoneVector_MapRef,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_d801 {
    #[inline]
    pub unsafe fn __emplace_unique_10c2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_85ef, bool> {
        __try_key_extraction_Node_ptr_Lambda_b402(
            __tree_d801___emplace_unique_10c2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_d801___emplace_unique_10c2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_8628(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_9452 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_9452::new_T_T_176(
            allocator_traits::<ZoneAllocator_92ec>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator_92ec>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_3de2(unique_ptr_9452::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_9452::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_60fd {
    #[inline]
    pub unsafe fn __emplace_unique_4ba7(
        this: *mut Self,
        __args: *mut pair_const_Node_ptr_e8ba,
    ) -> pair<__tree_iterator_145d, bool> {
        __try_key_extraction_Node_ptr_Lambda_f032(
            __tree_60fd___emplace_unique_4ba7_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_60fd___emplace_unique_4ba7_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl __tree_52ea {
    #[inline]
    pub unsafe fn __emplace_unique_e2f4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e97e, bool> {
        __try_key_extraction_Node_ptr_Lambda_2b3f(
            __tree_52ea___emplace_unique_e2f4_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_52ea___emplace_unique_e2f4_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_Node_ptr_FieldInfo(
        this: *mut Self,
        __args: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_e97e, bool> {
        __try_key_extraction_Node_ptr_Lambda_2d28(
            __tree_52ea___emplace_unique_pair_Node_ptr_FieldInfo_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_52ea___emplace_unique_pair_Node_ptr_FieldInfo_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_f63e(
        this: *mut Self,
        __args: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_e97e, bool> {
        __try_key_extraction_Node_ptr_Lambda_ebda(
            __tree_52ea___emplace_unique_f63e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_52ea___emplace_unique_f63e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn ctor___tree_52ea_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        (*this).__node_alloc_ =
            allocator_traits::<ZoneAllocator<__tree_node_f711>>::select_on_container_copy_construction(
                *Self::__node_alloc_const(__t),
            );
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f711, __tree_node_base_void_ptr>(
                Self::__Cr___copy_construct_tree_T_bfa19(this, Self::__root::<__tree_node_f711>(__t)),
            );
        (*Self::__root::<__tree_node_f711>(this)).base.__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __construct_node_459e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_faec {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_faec::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_f711>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_f711>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_891a(unique_ptr_faec::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_faec::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_6b46 {
    #[inline]
    pub unsafe fn __emplace_unique_Node_ptr_ref_2044(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_7e95, bool> {
        __try_key_extraction_Node_ptr_Lambda_3607(
            __tree_6b46___emplace_unique_Node_ptr_ref_2044_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6b46___emplace_unique_Node_ptr_ref_2044_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_Node_ptr_ref_3f03(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_7e95, bool> {
        __try_key_extraction_Node_ptr_Lambda_4317(
            __tree_6b46___emplace_unique_Node_ptr_ref_3f03_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6b46___emplace_unique_Node_ptr_ref_3f03_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl __tree_e066 {
    #[inline]
    pub unsafe fn __emplace_unique_7308(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut RpoNumber>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_0e90, bool> {
        __try_key_extraction_RpoNumber_Lambda_9d64(
            __tree_e066___emplace_unique_7308_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e066___emplace_unique_7308_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_dd07 {
    #[inline]
    pub unsafe fn __emplace_unique_97df(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> pair<__tree_iterator_1ac4, bool> {
        __try_key_extraction_ea98(
            __tree_dd07___emplace_unique_97df_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_dd07___emplace_unique_97df_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_4c3b(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    ) -> pair<__tree_iterator_1ac4, bool> {
        __try_key_extraction_f54d(
            __tree_dd07___emplace_unique_4c3b_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_dd07___emplace_unique_4c3b_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_TopLevelLiveRange_ptr(
        this: *mut Self,
        __v: *const *mut TopLevelLiveRange,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_b09d>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_2148::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_2148::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_b09d::__get_value(nd),
            );
            if __lazy_compare_result::<
                LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
                *mut TopLevelLiveRange,
            >::__Cr___less_const_dc9de(&raw const comp_res)
            {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b09d,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b09d>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<
                LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
                *mut TopLevelLiveRange,
            >::__Cr___greater_const_d5f6e(&raw const comp_res)
            {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b09d,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b09d>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b09d, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_2953(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> unique_ptr_d557 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_d557::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_b09d>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_b09d>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e647(unique_ptr_d557::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_d557::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_5296(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    ) -> unique_ptr_d557 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_d557::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_b09d>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_b09d>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1f46(unique_ptr_d557::op_deref(&raw const h), na, __args);
        (*unique_ptr_d557::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_af6c {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_aba7d(
        this: *mut Self,
        __args: *const Variable,
        __args_2: *const *mut Node,
    ) -> pair<__tree_iterator_5d4c, bool> {
        __try_key_extraction_Variable_Lambda_77ed(
            __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_b6845 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1090_6a1aa {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_2ac14(
        this: *mut Self,
        __args: *mut Variable,
        __args_2: *mut *mut Node,
    ) -> pair<__tree_iterator_5d4c, bool> {
        __try_key_extraction_Variable_Lambda_0328(
            __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_f1243 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1090_ac88a {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn find_Variable(this: *mut Self, __key: *const Variable) -> __tree_iterator_5d4c {
        let mut parts = Self::__find_equal_Variable(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_1af7>(this);
        }
        __tree_iterator_5d4c::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_1af7,
        >(*match_))
    }

    #[inline]
    pub unsafe fn find_Variable_const(this: *const Self, __key: *const Variable) -> __tree_const_iterator_127a {
        let mut parts = Self::__find_equal_Variable_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_127a::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_1af7,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_Variable_const(
        this: *const Self,
        __v: *const Variable,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_Variable(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_Variable(
        this: *mut Self,
        __v: *const Variable,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_1af7>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<Variable, *mut Node>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_ca20::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_ca20::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_1af7::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, Variable>::__Cr___less_const_94202(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_1af7,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1af7>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, Variable>::__Cr___greater_const_77666(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_1af7,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1af7>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1af7, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __erase_unique_Variable(this: *mut Self, __k: *const Variable) -> usize {
        let i = Self::find_Variable(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<Variable, *mut Node>, __tree_node_1af7>(
            i,
            Self::end::<__tree_node_1af7>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_127a::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_141c {
    #[inline]
    pub unsafe fn __emplace_unique_82d9(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_6757, bool> {
        __try_key_extraction_OpIndex_Lambda_9d54(
            __tree_141c___emplace_unique_82d9_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_141c___emplace_unique_82d9_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_OpIndex_usize(
        this: *mut Self,
        __args: *mut pair<OpIndex, usize>,
    ) -> pair<__tree_iterator_6757, bool> {
        __try_key_extraction_OpIndex_Lambda_28d8(
            __tree_141c___emplace_unique_pair_const_OpIndex_usize_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_141c___emplace_unique_pair_const_OpIndex_usize_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_OpIndex_OpIndex_ref_1259_fd146(
        this: *mut Self,
        __key: *const OpIndex,
    ) -> __tree_iterator_6757 {
        let mut parts = Self::__Cr___find_equal_OpIndex_OpIndex_ref_1944_439a2(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_817c>(this);
        }
        __tree_iterator_6757::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_817c,
        >(*match_))
    }

    pub unsafe fn __Cr___find_equal_OpIndex_OpIndex_ref_1944_439a2(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_817c>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<OpIndex, usize>(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_1817::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_1817::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_817c::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___less_const_df470(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_817c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___greater_const_1cc59(&raw const comp_res)
            {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_817c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_817c, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_0f0b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_cd51 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_cd51::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_817c>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_817c>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_fdf0(unique_ptr_cd51::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cd51::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___erase_unique_OpIndex_OpIndex_ref_2222_c138c(this: *mut Self, __k: *const OpIndex) -> usize {
        let i = Self::__Cr_find_OpIndex_OpIndex_ref_1259_fd146(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<OpIndex, usize>, __tree_node_817c>(
            i,
            Self::end::<__tree_node_817c>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_63ed::__Cr_new_T_f762f(i));
        1
    }

    pub unsafe fn __Cr___count_unique_OpIndex_OpIndex_ref_const_2244_b85c3(
        this: *const Self,
        __k: *const OpIndex,
    ) -> usize {
        let mut rt_ = Self::__root::<__tree_node_817c>(this);
        let comp = __lazy_synth_three_way_comparator_7e2b::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_7e2b::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __k,
                __tree_node_817c::__get_value(rt_),
            );
            if __lazy_compare_result_less_OpIndex_OpIndex_OpIndex::__Cr___less_const_f446f(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(
                    (*rt_).base.base.__left_,
                );
            } else if __lazy_compare_result_less_OpIndex_OpIndex_OpIndex::__Cr___greater_const_168ac(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(
                    (*rt_).base.__right_,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_7e15 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_OpIndex_OpIndex_ref(
        this: *mut Self,
        __args: *const pair<OpIndex, OpIndex>,
    ) -> pair<__tree_iterator_3734, bool> {
        __try_key_extraction_OpIndex_Lambda_5e44(
            __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_c4b2(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3734, bool> {
        __try_key_extraction_OpIndex_Lambda_c6b8(
            __tree_7e15___emplace_unique_c4b2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_7e15___emplace_unique_c4b2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_OpIndex_OpIndex(
        this: *mut Self,
        __args: *mut pair<OpIndex, OpIndex>,
    ) -> pair<__tree_iterator_3734, bool> {
        __try_key_extraction_OpIndex_Lambda_93a9(
            __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __Cr___find_equal_OpIndex_OpIndex_ref_1944_d8504(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_bc6c>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<OpIndex, OpIndex>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_70f1::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_70f1::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_bc6c::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___less_const_df470(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_bc6c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bc6c>(
                    (*nd).base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___greater_const_1cc59(&raw const comp_res)
            {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_bc6c,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bc6c>(
                    (*nd).__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_bc6c, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_5e8d(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const OpIndex>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_f40c {
        let na = Self::__node_alloc::<allocator<__tree_node_bc6c>>(this);
        let mut h = unique_ptr_f40c::new_T_T_176(
            allocator_traits::<allocator<__tree_node_bc6c>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_bc6c>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_39c2(unique_ptr_f40c::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_f40c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_b11a {
    #[inline]
    pub unsafe fn __emplace_unique_9e2a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __args_3: *mut __Cr_tuple_39ed7<*mut *mut Zone>,
    ) -> pair<__tree_iterator_3dda, bool> {
        __try_key_extraction_3bc1(
            __tree_b11a___emplace_unique_9e2a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b11a___emplace_unique_9e2a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1803(
        this: *mut Self,
        __args: *mut *mut InlinedAllocation,
        __args_2: *mut *mut Zone,
    ) -> pair<__tree_iterator_3dda, bool> {
        __try_key_extraction_502d(
            __tree_b11a___emplace_unique_1803_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b11a___emplace_unique_1803_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_2b44(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __args_3: *mut __Cr_tuple_39ed7<*mut *mut Zone>,
    ) -> unique_ptr_d6de {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_d6de::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_4a0d>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_4a0d>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0089(unique_ptr_d6de::op_deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_d6de::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_8b58(
        this: *mut Self,
        __args: *mut *mut InlinedAllocation,
        __args_2: *mut *mut Zone,
    ) -> unique_ptr_d6de {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_d6de::new_T_T_176(
            allocator_traits::<ZoneAllocator<__tree_node_4a0d>>::__Cr_allocate_T_usize_f3f93(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node_4a0d>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_b853(unique_ptr_d6de::op_deref(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_d6de::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_02d0 {
    #[inline]
    pub unsafe fn __emplace_unique_ValueNode_ptr_ref_NodeUse(
        this: *mut Self,
        __args: *mut *mut ValueNode,
        __args_2: *mut LiveRangeAndNextUseProcessor_NodeUse,
    ) -> pair<__tree_iterator_6baa, bool> {
        __try_key_extraction_ValueNode_ptr_4e9e(
            __tree_02d0___emplace_unique_ValueNode_ptr_ref_NodeUse_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_02d0___emplace_unique_ValueNode_ptr_ref_NodeUse_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }
}

impl __tree_40f9 {
    #[inline]
    pub unsafe fn __emplace_unique_tuple_ValueNode_ptr_i32_ref(
        this: *mut Self,
        __args: *const tuple_ValueNode_ptr_i32,
    ) -> pair<__tree_iterator_d627, bool> {
        __try_key_extraction_8585(
            __tree_40f9___emplace_unique_tuple_ValueNode_ptr_i32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_40f9___emplace_unique_tuple_ValueNode_ptr_i32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_bcda(
        this: *mut Self,
        mut __first: __tree_const_iterator_9905,
        __last: __tree_const_iterator_9905,
    ) {
        if __Cr_op_eq_T_T_750d1::<
            tuple_ValueNode_ptr_i32,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >(__first, __last)
        {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_2770::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_cb3b5(
                        this,
                        __tree_const_iterator_9905::__Cr_op_deref_const_5e1ef(&raw const __first),
                    ))
                    .0,
                )),
            );
            __tree_const_iterator_9905::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >(this))));
        while __Cr_op_ne_T_T_76893::<
            tuple_ValueNode_ptr_i32,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >(__first, __last)
        {
            __try_key_extraction_e15b(
                __tree_40f9___insert_range_unique_bcda_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_40f9___insert_range_unique_bcda_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_const_iterator_9905::__Cr_op_deref_const_5e1ef(&raw const __first),
            );
            __tree_const_iterator_9905::op_inc(&raw mut __first);
        }
    }

    pub unsafe fn __find_equal_tuple_ValueNode_ptr_i32(
        this: *mut Self,
        __v: *const tuple_ValueNode_ptr_i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_f28c::call_tuple_ValueNode_ptr_i32_ref(
                __v,
                __Cr___tree_node_c55ed::<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_u32_ref_1076(
        this: *mut Self,
        __args: *const u32,
    ) -> pair<__tree_iterator_u32_7c70, bool> {
        __Cr___try_key_extraction_u32_Lambda_Lambda_u32_ref_Lambda_Lambda_u32_ref_106_cc459(
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_u32(
        this: *mut Self,
        __v: *const u32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<u32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_u32_u32::call_u32_ref(
                *__v,
                *<__Cr___tree_node_51565<u32>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u32>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref(
        this: *mut Self,
        __args: *const u32,
    ) -> pair<__tree_iterator_u32_7c70, bool> {
        __Cr___try_key_extraction_u32_Lambda_Lambda_u32_ref_Lambda_Lambda_u32_ref_106_04386(
            __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_u32(this: *mut Self, __args: *mut u32) -> pair<__tree_iterator_u32_7c70, bool> {
        __try_key_extraction_u32_Lambda_Lambda_u32(
            __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_u32(this: *mut Self, __key: *const u32) -> __tree_iterator_u32_7c70 {
        let mut parts = Self::__find_equal_u32(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_51565<u32>>(this);
        }
        __tree_iterator_u32_7c70::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u32>,
        >(*match_))
    }

    pub unsafe fn __find_equal_u32(
        this: *mut Self,
        __v: *const u32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<u32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_u32_u32::call_u32_ref(
                *__v,
                *<__Cr___tree_node_51565<u32>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u32>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_usize_ref_1076(
        this: *mut Self,
        __args: *const usize,
    ) -> pair<__tree_iterator_usize_c8e3, bool> {
        __try_key_extraction_usize_Lambda_Lambda_usize_ref(
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_usize(this: *mut Self, __key: *const usize) -> __tree_iterator_usize_c8e3 {
        let mut parts = Self::__Cr___find_equal_usize_ref_1944_45287(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<usize, usize>>(this);
        }
        __tree_iterator_usize_c8e3::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<usize, usize>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node_usize_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<usize, usize>,
        __construct: __tree_usize_less_usize_allocator_usize___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<usize, usize> {
        if __src.is_null() {
            return std::ptr::null_mut::<__Cr___tree_node_c55ed<usize, usize>>();
        }
        let mut new_node = __tree_usize_less_usize_allocator_usize___copy_construct_tree_Lambda::call_usize_ref(
            &raw const __construct,
            *__Cr___tree_node_c55ed::<usize, usize>::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_9896::new_T_T_176(
            Self::__construct_from_tree_Lambda___tree_node_usize_void_ptr_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<usize, usize>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_usize_less_usize_allocator_usize___tree_deleter::new(
                this as *mut allocator___tree_node_usize_void_ptr,
            ),
        );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda___tree_node_usize_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<usize, usize>,
            >((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_242f::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<usize, usize>,
            __tree_node_base_void_ptr,
        >(unique_ptr_9896::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<usize, usize>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<usize, usize>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<usize, usize>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_usize_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<usize, usize>,
    ) -> *mut __Cr___tree_node_c55ed<usize, usize> {
        Self::__construct_from_tree_Lambda___tree_node_usize_void_ptr_ptr(
            this,
            __src,
            __tree_usize_less_usize_allocator_usize___copy_construct_tree_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
        )
    }

    pub unsafe fn ctor___tree_usize_less_usize_allocator_usize_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator___tree_node_usize_void_ptr>::select_on_container_copy_construction(
            *Self::__node_alloc_const::<allocator___tree_node_usize_void_ptr>(__t),
        );
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<usize, usize>,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node_usize_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<usize, usize>>(__t),
        ));
        (*Self::__root::<__Cr___tree_node_c55ed<usize, usize>>(this)).base.__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __emplace_unique_ElementsKind_ref(
        this: *mut Self,
        __args: *const ElementsKind,
    ) -> pair<__tree_iterator_u8_07f8, bool> {
        __try_key_extraction_ElementsKind_a866(
            __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_ElementsKind(
        this: *mut Self,
        __args: *mut ElementsKind,
    ) -> pair<__tree_iterator_u8_07f8, bool> {
        __try_key_extraction_ElementsKind_a927(
            __tree_ElementsKind_2161___emplace_unique_ElementsKind_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_ElementsKind_2161___emplace_unique_ElementsKind_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_fe66(
        this: *mut Self,
        mut __first: *const ElementsKind,
        __last: *const ElementsKind,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<u8>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_node_base_void_ptr>(
                    unique_ptr_9a34::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_db0f1(this, *__first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u8>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u8>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_51565<u8>>(this))));
        while __first != __last {
            __try_key_extraction_ElementsKind_ccf8(
                __tree_ElementsKind_2161___insert_range_unique_fe66_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_ElementsKind_2161___insert_range_unique_fe66_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    pub unsafe fn __find_equal_ElementsKind(
        this: *mut Self,
        __v: *const ElementsKind,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<u8>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<ElementsKind>(*Self::__Cr_value_comp_675a7(this));
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, u8>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, u8>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<u8>>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, u8>::__Cr___less_const_b6587(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u8>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u8>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, u8>::__Cr___greater_const_9eaf5(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<u8>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u8>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_165f {
    #[inline]
    pub unsafe fn __emplace_unique_Handle_SourceTextModule(
        this: *mut Self,
        __args: *mut Handle<SourceTextModule>,
    ) -> pair<__tree_iterator_232b, bool> {
        __try_key_extraction_b333(
            __tree_165f___emplace_unique_Handle_SourceTextModule_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_165f___emplace_unique_Handle_SourceTextModule_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_Handle_SourceTextModule(
        this: *mut Self,
        __key: *const Handle<SourceTextModule>,
    ) -> __tree_iterator_232b {
        let mut parts = Self::__find_equal_Handle_SourceTextModule(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_Handle_SourceTextModule_void_ptr>(this);
        }
        __tree_iterator_232b::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_Handle_SourceTextModule_void_ptr,
        >(*match_))
    }

    pub unsafe fn __find_equal_Handle_SourceTextModule(
        this: *mut Self,
        __v: *const Handle<SourceTextModule>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_Handle_SourceTextModule_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_5f01::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_5f01::call(
                &raw const comp,
                __v,
                __tree_node_Handle_SourceTextModule_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_515e::__Cr___less_const_8a74a(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_Handle_SourceTextModule_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_Handle_SourceTextModule_void_ptr,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_515e::__Cr___greater_const_bc0a5(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_Handle_SourceTextModule_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_Handle_SourceTextModule_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_Handle_SourceTextModule_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_16d0 {
    #[inline]
    pub unsafe fn __emplace_unique_Tagged_AccessorPair_ref(
        this: *mut Self,
        __args: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> pair<__tree_iterator_1e46, bool> {
        __try_key_extraction_39ba(
            __tree_16d0___emplace_unique_Tagged_AccessorPair_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_16d0___emplace_unique_Tagged_AccessorPair_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_Tagged_AccessorPair(
        this: *mut Self,
        __key: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> __tree_iterator_1e46 {
        let mut parts = Self::__find_equal_Tagged_AccessorPair(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_Tagged_AccessorPair_void_ptr>(this);
        }
        __tree_iterator_1e46::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_Tagged_AccessorPair_void_ptr,
        >(*match_))
    }

    pub unsafe fn __find_equal_Tagged_AccessorPair(
        this: *mut Self,
        __v: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_Tagged_AccessorPair_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_66c33::<internal_Tagged_c3d49<AccessorPair>>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_less_3206::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_3206::call(
                &raw const comp,
                __v,
                __tree_node_Tagged_AccessorPair_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_e85a::__Cr___less_const_269d1(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_Tagged_AccessorPair_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_Tagged_AccessorPair_void_ptr,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_e85a::__Cr___greater_const_13b2e(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_Tagged_AccessorPair_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_Tagged_AccessorPair_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_Tagged_AccessorPair_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_Impl_ptr_1fa0 {
    #[inline]
    pub unsafe fn __emplace_unique_Impl_ptr_ref(
        this: *mut Self,
        __args: *const *mut CodeAssemblerVariable_Impl,
    ) -> pair<__tree_iterator_Impl_ptr_3381, bool> {
        __try_key_extraction_Impl_ptr_Lambda_1c19(
            __tree_Impl_ptr_1fa0___emplace_unique_Impl_ptr_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_Impl_ptr_1fa0___emplace_unique_Impl_ptr_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_Impl_ptr(
        this: *mut Self,
        __key: *const *mut CodeAssemblerVariable_Impl,
    ) -> __tree_iterator_Impl_ptr_3381 {
        let mut parts = Self::__find_equal_Impl_ptr(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>(
                this,
            );
        }
        __tree_iterator_Impl_ptr_3381::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(*match_))
    }

    pub unsafe fn __find_equal_Impl_ptr(
        this: *mut Self,
        __v: *const *mut CodeAssemblerVariable_Impl,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            CodeAssemblerVariable_ImplComparator,
            *mut CodeAssemblerVariable_Impl,
        >::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<
                CodeAssemblerVariable_ImplComparator,
                *mut CodeAssemblerVariable_Impl,
            >::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>::__get_value(
                    nd,
                ),
            );
            if __lazy_compare_result::<CodeAssemblerVariable_ImplComparator, *mut CodeAssemblerVariable_Impl>::__Cr___less_const_25f54(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<CodeAssemblerVariable_ImplComparator, *mut CodeAssemblerVariable_Impl>::__Cr___greater_const_9cab1(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __erase_unique_Impl_ptr(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> usize {
        let i = Self::find_Impl_ptr(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            *mut CodeAssemblerVariable_Impl,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(
            i,
            Self::end::<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_Impl_ptr_eb42::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_d3a8 {
    #[inline]
    pub unsafe fn __emplace_unique_InstructionOperand_ref(
        this: *mut Self,
        __args: *const InstructionOperand,
    ) -> pair<__tree_iterator_9011, bool> {
        __try_key_extraction_89f7(
            __tree_d3a8___emplace_unique_InstructionOperand_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_d3a8___emplace_unique_InstructionOperand_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_cb77(
        this: *mut Self,
        mut __first: __tree_const_iterator_a023,
        __last: __tree_const_iterator_a023,
    ) {
        if __Cr_op_eq_T_T_750d1::<InstructionOperand, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
            __first, __last,
        ) {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d5b1::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_cb3b5(
                        this,
                        __tree_const_iterator_a023::__Cr_op_deref_const_5e1ef(&raw const __first),
                    ))
                    .0,
                )),
            );
            __tree_const_iterator_a023::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
        >(this))));
        while __Cr_op_ne_T_T_76893::<InstructionOperand, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
            __first, __last,
        ) {
            __try_key_extraction_fbfd(
                __tree_d3a8___insert_range_unique_cb77_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_d3a8___insert_range_unique_cb77_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_const_iterator_a023::__Cr_op_deref_const_5e1ef(&raw const __first),
            );
            __tree_const_iterator_a023::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn find_InstructionOperand(this: *mut Self, __key: *const InstructionOperand) -> __tree_iterator_9011 {
        let mut parts = Self::__find_equal_InstructionOperand(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(this);
        }
        __tree_iterator_9011::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_InstructionOperand_ref_const_1267_bb1e9(
        this: *const Self,
        __key: *const InstructionOperand,
    ) -> __tree_const_iterator_a023 {
        let mut parts = Self::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_const_1437_f3cca(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_a023::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_InstructionOperand_InstructionOperand_ref_const_1437_f3cca(
        this: *const Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_InstructionOperand(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_InstructionOperand(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<OperandAsKeyLess, InstructionOperand>::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<OperandAsKeyLess, InstructionOperand>::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<InstructionOperand, InstructionOperand>::__get_value(nd),
            );
            if __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__Cr___less_const_430c3(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__Cr___greater_const_dbbc5(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___erase_unique_InstructionOperand_InstructionOperand_ref_2222_187e1(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> usize {
        let i = Self::find_InstructionOperand(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<InstructionOperand, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
            i,
            Self::end::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_a023::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_Candidate_5708 {
    #[inline]
    pub unsafe fn __emplace_unique_Candidate_ref(
        this: *mut Self,
        __args: *const JSInliningHeuristic_Candidate,
    ) -> pair<__tree_iterator_Candidate_b7bf, bool> {
        __try_key_extraction_Candidate_Lambda_ee12(
            __tree_Candidate_5708___emplace_unique_Candidate_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_Candidate_5708___emplace_unique_Candidate_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_Candidate(
        this: *mut Self,
        __v: *const JSInliningHeuristic_Candidate,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd =
            Self::__root::<__Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            JSInliningHeuristic_CandidateCompare,
            JSInliningHeuristic_Candidate,
        >::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<
                JSInliningHeuristic_CandidateCompare,
                JSInliningHeuristic_Candidate,
            >::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>::__get_value(nd),
            );
            if __lazy_compare_result::<JSInliningHeuristic_CandidateCompare, JSInliningHeuristic_Candidate>::__Cr___less_const_85ce4(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<JSInliningHeuristic_CandidateCompare, JSInliningHeuristic_Candidate>::__Cr___greater_const_206c6(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_RpoNumber_ec60 {
    #[inline]
    pub unsafe fn __emplace_unique_RpoNumber(
        this: *mut Self,
        __args: *mut RpoNumber,
    ) -> pair<__tree_iterator_RpoNumber_347c, bool> {
        __try_key_extraction_RpoNumber_Lambda_8656(
            __tree_RpoNumber_ec60___emplace_unique_RpoNumber_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_RpoNumber_ec60___emplace_unique_RpoNumber_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_RpoNumber(this: *const Self, __key: *const RpoNumber) -> __tree_const_iterator_RpoNumber_8633 {
        let mut parts = Self::__find_equal_RpoNumber_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_51565<RpoNumber>>(this);
        }
        __tree_const_iterator_RpoNumber_8633::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RpoNumber>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_RpoNumber_const(
        this: *const Self,
        __v: *const RpoNumber,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_RpoNumber(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_RpoNumber(
        this: *mut Self,
        __v: *const RpoNumber,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<RpoNumber>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<RpoNumber>(*Self::__Cr_value_comp_675a7(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, RpoNumber>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, RpoNumber>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<RpoNumber>>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, RpoNumber>::__Cr___less_const_b4af4(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RpoNumber>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RpoNumber>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, RpoNumber>::__Cr___greater_const_fd518(
                &raw const comp_res,
            ) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RpoNumber>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RpoNumber>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<RpoNumber>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_RpoNumber_b1c7 {
    #[inline]
    pub unsafe fn __emplace_unique_RpoNumber_ref(
        this: *mut Self,
        __args: *const RpoNumber,
    ) -> pair<__tree_iterator_RpoNumber_347c, bool> {
        __try_key_extraction_RpoNumber_Lambda_d8eb(
            __tree_RpoNumber_b1c7___emplace_unique_RpoNumber_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_RpoNumber_b1c7___emplace_unique_RpoNumber_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_RpoNumber(
        this: *mut Self,
        __v: *const RpoNumber,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<RpoNumber>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<RpoNumber>(*Self::value_comp(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, RpoNumber>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, RpoNumber>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<RpoNumber>>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, RpoNumber>::__Cr___less_const_b4af4(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RpoNumber>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RpoNumber>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, RpoNumber>::__Cr___greater_const_fd518(
                &raw const comp_res,
            ) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RpoNumber>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RpoNumber>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<RpoNumber>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_OpIndex_3013 {
    #[inline]
    pub unsafe fn __emplace_unique_OpIndex_ref(
        this: *mut Self,
        __args: *const OpIndex,
    ) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
        __try_key_extraction_OpIndex_Lambda_364a(
            __tree_OpIndex_3013___emplace_unique_OpIndex_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_OpIndex_3013___emplace_unique_OpIndex_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_OpIndex_OpIndex_ref_1259_0733f(
        this: *mut Self,
        __key: *const OpIndex,
    ) -> __tree_iterator_OpIndex_7dd7 {
        let mut parts = Self::__Cr___find_equal_OpIndex_OpIndex_ref_1944_a23ae(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_51565<OpIndex>>(this);
        }
        __tree_iterator_OpIndex_7dd7::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<OpIndex>,
        >(*match_))
    }

    pub unsafe fn __Cr___find_equal_OpIndex_OpIndex_ref_1944_a23ae(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<OpIndex>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<OpIndex>(*Self::value_comp(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, OpIndex>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, OpIndex>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<OpIndex>>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___less_const_df470(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<OpIndex>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<OpIndex>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, OpIndex>::__Cr___greater_const_1cc59(&raw const comp_res)
            {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<OpIndex>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<OpIndex>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<OpIndex>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___erase_unique_OpIndex_OpIndex_ref_2222_6b6a4(this: *mut Self, __k: *const OpIndex) -> usize {
        let i = Self::__Cr_find_OpIndex_OpIndex_ref_1259_0733f(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<OpIndex, __Cr___tree_node_51565<OpIndex>>(
            i,
            Self::end::<__Cr___tree_node_51565<OpIndex>>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_OpIndex_202a::__Cr_new_T_f762f(i));
        1
    }

    pub unsafe fn __Cr___count_unique_OpIndex_OpIndex_ref_const_2244_c8fdc(
        this: *const Self,
        __k: *const OpIndex,
    ) -> usize {
        let mut rt_ = Self::__root::<__Cr___tree_node_51565<OpIndex>>(this);
        let comp = __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex::call(
                &raw const comp,
                __k,
                <__Cr___tree_node_51565<OpIndex>>::__get_value(rt_),
            );
            if __lazy_compare_result_less_OpIndex_OpIndex_OpIndex::__Cr___less_const_f446f(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<OpIndex>,
                >((*rt_).base.__left_);
            } else if __lazy_compare_result_less_OpIndex_OpIndex_OpIndex::__Cr___greater_const_168ac(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<OpIndex>,
                >((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_c6c1 {
    #[inline]
    pub unsafe fn __emplace_unique_StoreLoadInfo_StoreOp_ref(
        this: *mut Self,
        __args: *const StoreLoadInfo<StoreOp>,
    ) -> pair<__tree_iterator_cf3d, bool> {
        __try_key_extraction_9728(
            __tree_c6c1___emplace_unique_StoreLoadInfo_StoreOp_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_c6c1___emplace_unique_StoreLoadInfo_StoreOp_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_StoreLoadInfo_StoreOp(
        this: *mut Self,
        __v: *const StoreLoadInfo<StoreOp>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_StoreLoadInfo_StoreOp_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1::call(
                &raw const comp,
                __v,
                __tree_node_StoreLoadInfo_StoreOp_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_StoreInfoCompare_604e::__Cr___less_const_ee558(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_StoreLoadInfo_StoreOp_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_StoreLoadInfo_StoreOp_void_ptr,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_StoreInfoCompare_604e::__Cr___greater_const_42036(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_StoreLoadInfo_StoreOp_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_StoreLoadInfo_StoreOp_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_StoreLoadInfo_StoreOp_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_PropertyKey_fe47 {
    #[inline]
    pub unsafe fn __emplace_unique_PropertyKey_ref(
        this: *mut Self,
        __args: *const PropertyKey,
    ) -> pair<__tree_iterator_PropertyKey_d74c, bool> {
        __try_key_extraction_PropertyKey_8a3a(
            __tree_PropertyKey_fe47___emplace_unique_PropertyKey_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_PropertyKey_fe47___emplace_unique_PropertyKey_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_PropertyKey(
        this: *mut Self,
        __args: *mut PropertyKey,
    ) -> pair<__tree_iterator_PropertyKey_d74c, bool> {
        __try_key_extraction_PropertyKey_e36b(
            __tree_PropertyKey_fe47___emplace_unique_PropertyKey_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_PropertyKey_fe47___emplace_unique_PropertyKey_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_a88f(
        this: *mut Self,
        mut __first: __tree_const_iterator_PropertyKey_d7fb,
        __last: __tree_const_iterator_PropertyKey_d7fb,
    ) {
        if __Cr_op_eq_T_T_750d1::<PropertyKey, __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(__first, __last) {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e764::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_cb3b5(
                        this,
                        __tree_const_iterator_PropertyKey_d7fb::__Cr_op_deref_const_5e1ef(&raw const __first),
                    ))
                    .0,
                )),
            );
            __tree_const_iterator_PropertyKey_d7fb::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
        >(this))));
        while __Cr_op_ne_T_T_76893::<PropertyKey, __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(__first, __last) {
            __try_key_extraction_PropertyKey_3154(
                __tree_PropertyKey_fe47___insert_range_unique_a88f_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_PropertyKey_fe47___insert_range_unique_a88f_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_const_iterator_PropertyKey_d7fb::__Cr_op_deref_const_5e1ef(&raw const __first),
            );
            __tree_const_iterator_PropertyKey_d7fb::op_inc(&raw mut __first);
        }
    }

    pub unsafe fn __find_equal_PropertyKey(
        this: *mut Self,
        __v: *const PropertyKey,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<PropertyKey>(*Self::value_comp(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, PropertyKey>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, PropertyKey>::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<PropertyKey, PropertyKey>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, PropertyKey>::__Cr___less_const_65dda(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, PropertyKey>::__Cr___greater_const_37036(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<PropertyKey, PropertyKey>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_ValueNode_ptr_6a81 {
    #[inline]
    pub unsafe fn __emplace_unique_ValueNode_ptr(
        this: *mut Self,
        __args: *mut *mut ValueNode,
    ) -> pair<__tree_iterator_ValueNode_ptr_d29b, bool> {
        __try_key_extraction_ValueNode_ptr_e2f8(
            __tree_ValueNode_ptr_6a81___emplace_unique_ValueNode_ptr_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_ValueNode_ptr_6a81___emplace_unique_ValueNode_ptr_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_f569___emplace_unique_const_MemoryChunk_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_MemoryChunk_ptr_ref(
        this: *const Self,
        __key: *const *const MemoryChunk,
        __args2: *mut *const MemoryChunk,
    ) -> pair<__tree_iterator_c11e, bool> {
        let mut parts = __tree_f569::__Cr___find_equal_T_1944_09099((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f569::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_f569::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d35e::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_d35e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_c11e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_c11e::new_T(r), inserted)
    }
}

impl __tree_3e43___emplace_unique_const_AstModuleRequest_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_AstModuleRequest_ptr_ref(
        this: *const Self,
        __key: *const *const SourceTextModuleDescriptor_AstModuleRequest,
        __args2: *mut *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> pair<__tree_iterator_6e90, bool> {
        let mut parts = __tree_3e43::__find_equal_const_AstModuleRequest_ptr((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<
                *const SourceTextModuleDescriptor_AstModuleRequest,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3e43::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_3e43::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                        *const SourceTextModuleDescriptor_AstModuleRequest,
                    >,
                    __tree_node_base_void_ptr,
                >(unique_ptr_9d21::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_9d21::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6e90, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6e90::new_T(r), inserted)
    }
}

impl __tree_const_Block_ptr_46e2___emplace_unique_Block_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Block_ptr_ref(
        this: *const Self,
        __key: *const *const crate::src::compiler::turboshaft::graph::Block,
        __args2: *const *const crate::src::compiler::turboshaft::graph::Block,
    ) -> pair<__tree_iterator_const_Block_ptr_731e, bool> {
        let mut parts = __tree_const_Block_ptr_46e2::__find_equal_const_Block_ptr((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<
                *const crate::src::compiler::turboshaft::graph::Block,
                *const crate::src::compiler::turboshaft::graph::Block,
            >,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_const_Block_ptr_46e2::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_const_Block_ptr_46e2::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        *const crate::src::compiler::turboshaft::graph::Block,
                        *const crate::src::compiler::turboshaft::graph::Block,
                    >,
                    __tree_node_base_void_ptr,
                >(unique_ptr_c2de::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_c2de::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_const_Block_ptr_731e, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_const_Block_ptr_731e::new_T(r),
            inserted,
        )
    }
}

impl __tree_WeakCallbackItem_8269___emplace_unique_WeakCallbackItem_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_WeakCallbackItem_ref(
        this: *const Self,
        __key: *const MarkingWorklists_WeakCallbackItem,
        __args2: *const MarkingWorklists_WeakCallbackItem,
    ) -> pair<__tree_iterator_WeakCallbackItem_d9f6, bool> {
        let mut parts = __tree_WeakCallbackItem_8269::__find_equal_WeakCallbackItem((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_WeakCallbackItem_8269::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_WeakCallbackItem_8269::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_19c8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_19c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_WeakCallbackItem_d9f6, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_WeakCallbackItem_d9f6::new_T(r),
            inserted,
        )
    }
}

impl __tree_i32_less_i32_allocator_i32___emplace_unique_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_e6950(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        let mut parts =
            __tree_i32_less_i32_allocator_i32::__Cr___find_equal_i32_i32_ref_1944_48fc2((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_i32_less_i32_allocator_i32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_8cd4::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_8cd4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i32_4dcd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i32_4dcd::new_T(r), inserted)
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator___emplace_unique_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_a1ae0(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        let mut parts =
            __tree_i32_less_i32_ZoneIntAllocator::__Cr___find_equal_i32_ref_1944_467c9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_i32_less_i32_ZoneIntAllocator::__Cr___construct_node_T_2042_28a87((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_i32_less_i32_ZoneIntAllocator::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_d598::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d598::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i32_4dcd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i32_4dcd::new_T(r), inserted)
    }
}

impl __tree_c15b___emplace_unique_1945_Lambda_1078 {
    #[inline]
    pub unsafe fn call_AstRawString_ptr_ref_pair_e054_ref_const(
        this: *const Self,
        __key: *const *const AstRawString,
        __args2: *mut pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    ) -> pair<__tree_iterator_f7aa, bool> {
        let mut parts =
            __tree_c15b::__Cr___find_equal_const_AstRawString_ptr_AstRawString_ptr_ref_1944_21de6((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c9a1>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c15b::__Cr___construct_node_T_2042_885d5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_c15b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c9a1, __tree_node_base_void_ptr>(
                    unique_ptr_03cb::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_03cb::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f7aa, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f7aa::new_T(r), inserted)
    }
}

impl __tree_a9f2___emplace_unique_989c_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_AstRawString_ptr_ref_AstRawString_ptr_ref_Entry_36d59(
        this: *const Self,
        __key: *const *const AstRawString,
        __args2: *const *const AstRawString,
        __args2_3: *mut *const SourceTextModuleDescriptor_Entry,
    ) -> pair<__tree_iterator_f7aa, bool> {
        let mut parts = __tree_a9f2::__find_equal_AstRawString_ptr_ref_1944((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c9a1>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a9f2::__Cr___construct_node_T_T_2042_42e83((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_a9f2::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c9a1, __tree_node_base_void_ptr>(
                    unique_ptr_03cb::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_03cb::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f7aa, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f7aa::new_T(r), inserted)
    }
}

impl __tree_6a1b___emplace_unique_a182_Lambda_1078 {
    #[inline]
    pub unsafe fn call_AstRawString_ptr_ref_pair_e2bc_ref_const(
        this: *const Self,
        __key: *const *const AstRawString,
        __args2: *mut pair_e2bc,
    ) -> pair<__tree_iterator_e799, bool> {
        let mut parts =
            __tree_6a1b::__Cr___find_equal_const_AstRawString_ptr_AstRawString_ptr_ref_1944_a5e5e((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6a1b::__Cr___construct_node_T_2042_14ca7((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_6a1b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_295d::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_295d::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e799, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e799::new_T(r), inserted)
    }
}

impl __tree_b5e7___emplace_unique_248c_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_AstRawString_ptr_ref_AstRawString_ptr_ref_Entry_05b31(
        this: *const Self,
        __key: *const *const AstRawString,
        __args2: *mut *const AstRawString,
        __args2_3: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> pair<__tree_iterator_d174, bool> {
        let mut parts = __tree_b5e7::__find_equal_AstRawString_ptr_ref_1944((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b5e7::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_b5e7::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_node_base_void_ptr>(
                    unique_ptr_28d4::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_28d4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d174, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d174::new_T(r), inserted)
    }
}

impl __tree_dd37___emplace_unique_void_ptr_ptr_ref_mutrtcvoid_Lambda_1078 {
    #[inline]
    pub unsafe fn call_void_ptr_ptr_ref(
        this: *const Self,
        __key: *const *mut *const rt::c_void,
        __args2: *mut *mut *const rt::c_void,
        __args2_3: *mut *mut rt::c_void,
    ) -> pair<__tree_iterator_5588, bool> {
        let mut parts = __tree_dd37::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a66a>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dd37::__construct_node_void_ptr_ptr_ref_mutrtcvoid((*this).this_, *__args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_dd37::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a66a, __tree_node_base_void_ptr>(
                    unique_ptr_500e::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_500e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5588, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5588::new_T(r), inserted)
    }
}

impl __tree_8929___emplace_unique_358e_Lambda_1078 {
    #[inline]
    pub unsafe fn call_f64_ref(
        this: *const Self,
        __key: *const f64,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const f64>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3062, bool> {
        let mut parts = __tree_8929::__find_equal_f64((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_f64_u32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_8929::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_cbed7(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_8929::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_f64_u32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_5b85::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_5b85::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3062, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3062::new_T(r), inserted)
    }
}

impl __tree_1444___emplace_unique_i32_ref_OsrScopeState_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_OsrScopeState_ref_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_3: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> pair<__tree_iterator_f0f7, bool> {
        let mut parts = __tree_1444::__Cr___find_equal_i32_ref_1944_44631((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_53ab>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_1444::__construct_node_i32_ref_OsrScopeState_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_1444::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_53ab, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_017f_9017f::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_017f_9017f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f0f7, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f0f7::new_T(r), inserted)
    }
}

impl __tree_44c8___emplace_unique_f8c4_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_97045(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_50e4, bool> {
        let mut parts = __tree_44c8::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_cc8f>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_44c8::__construct_node_0da2((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_44c8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_cc8f, __tree_node_base_void_ptr>(
                    unique_ptr_a31d::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_a31d::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_50e4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_50e4::new_T(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_9a3a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_cb8cd(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut parts = __tree_b4ae::__Cr___find_equal_i32_ref_1944_6bd21((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_84a5((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cba8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __Cr___tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078_790c6 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_i32_ref_const_be5f6(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
        __args2_3: *mut i32,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut parts = __tree_6390::__Cr___find_equal_i32_ref_1944_9b9b5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6390::__construct_node_i32_ref_i32_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1328::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __tree_6390___emplace_unique_7d92_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_8b9c6(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut parts = __tree_6390::__Cr___find_equal_i32_ref_1944_9b9b5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6390::__construct_node_aa08((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1328::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __tree_6390___emplace_unique_04bb_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_d2b50(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut parts = __tree_6390::__Cr___find_equal_i32_ref_1944_9b9b5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6390::__construct_node_fcd9((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1328::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __tree_6390___emplace_unique_pair_const_i32_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_const_i32_i32_ref_const_7f947(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut parts = __tree_6390::__Cr___find_equal_i32_ref_1944_9b9b5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6390::__Cr___construct_node_T_2042_d95b9((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1328::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __tree_d3a3___emplace_unique_676c_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_2f99d(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_be99, bool> {
        let mut parts = __tree_d3a3::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_84b9>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d3a3::__construct_node_a70c((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_d3a3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_84b9, __tree_node_base_void_ptr>(
                    unique_ptr_1a91::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_1a91::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_be99, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_be99::new_T(r), inserted)
    }
}

impl __tree_42da___emplace_unique_8661_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_4658d(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d90d, bool> {
        let mut parts = __tree_42da::__Cr___find_equal_i32_ref_1944_06cab((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_42da::__construct_node_726a((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_42da::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_375e::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_375e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d90d, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d90d::new_T(r), inserted)
    }
}

impl __tree_108d___emplace_unique_7a85_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_aa413(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f3ff, bool> {
        let mut parts = __tree_108d::__Cr___find_equal_i32_ref_1944_6bd21((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f713>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_108d::__construct_node_37cf((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_108d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f713, __tree_node_base_void_ptr>(
                    unique_ptr_4346::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_4346::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f3ff, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f3ff::new_T(r), inserted)
    }
}

impl __tree_bd99___emplace_unique_pair_const_i32_BasicBlock_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_const_i32_BasicBlock_ptr_ref_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, *mut BasicBlock>,
    ) -> pair<__tree_iterator_423b, bool> {
        let mut parts = __tree_bd99::__Cr___find_equal_i32_ref_1944_b03a5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ebeb>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_bd99::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_bd99::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_ebeb, __tree_node_base_void_ptr>(
                    unique_ptr_342a::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_342a::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_423b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_423b::new_T(r), inserted)
    }
}

impl __tree_e626___emplace_unique_7764_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_94bf0(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d127, bool> {
        let mut parts = __tree_e626::__Cr___find_equal_i32_ref_1944_b03a5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3004>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e626::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_bcae7(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_e626::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3004, __tree_node_base_void_ptr>(
                    unique_ptr_b609::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_b609::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d127, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d127::new_T(r), inserted)
    }
}

impl __tree_e423___emplace_unique_i32_ref_395c_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_PersistentMap_Node_ptr_FieldOrE_9df62(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
        __args2_3: *const compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair<__tree_iterator_acd4, bool> {
        let mut parts = __tree_e423::__Cr___find_equal_i32_ref_1944_44631((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e423::__Cr___construct_node_T_T_2042_55b89((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_e423::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_6888_a6888::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_6888_a6888::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_acd4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_acd4::new_T(r), inserted)
    }
}

impl __tree_e423___emplace_unique_i32_ref_28a3_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_PersistentMap_Node_ptr_FieldOrE_0a38a(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_3: *mut compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair<__tree_iterator_acd4, bool> {
        let mut parts = __tree_e423::__Cr___find_equal_i32_ref_1944_44631((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e423::__Cr___construct_node_T_T_2042_2b415((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_e423::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_6888_a6888::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_6888_a6888::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_acd4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_acd4::new_T(r), inserted)
    }
}

impl __tree_fa61___emplace_unique_pair_i32_PhiMapValue_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_i32_PhiMapValue_ptr_ref_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, *mut RegisterAllocationData_PhiMapValue>,
    ) -> pair<__tree_iterator_4bc5, bool> {
        let mut parts = __tree_fa61::__Cr___find_equal_i32_ref_1944_b03a5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_48d6>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_fa61::__Cr___construct_node_T_2042_885d5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_fa61::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_48d6, __tree_node_base_void_ptr>(
                    unique_ptr_7dab::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_7dab::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_4bc5, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_4bc5::new_T(r), inserted)
    }
}

impl __tree_25a5___emplace_unique_pair_const_i32_ContextScopeInfo_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_const_i32_ContextScopeInfo_ref_con(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, ContextScopeInfo>,
    ) -> pair<__tree_iterator_a6cd, bool> {
        let mut parts = __tree_25a5::__Cr___find_equal_i32_ref_1944_44631((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_732c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_25a5::__Cr___construct_node_T_2042_5884d((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_25a5::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_732c, __tree_node_base_void_ptr>(
                    unique_ptr_c33c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_c33c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a6cd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a6cd::new_T(r), inserted)
    }
}

impl __tree_a958___emplace_unique_a4cb_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_c23c3(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e942, bool> {
        let mut parts = __tree_a958::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1ad7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a958::__construct_node_1c4b((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_a958::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1ad7, __tree_node_base_void_ptr>(
                    unique_ptr_cd43::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_cd43::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e942, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e942::new_T(r), inserted)
    }
}

impl __tree_495b___emplace_unique_isize_ref_cacc_Lambda_1078 {
    #[inline]
    pub unsafe fn call_isize_ref_isize_ref_ProtocolPromiseHandler_ptr_(
        this: *const Self,
        __key: *const isize,
        __args2: *mut isize,
        __args2_3: *mut *mut InjectedScript_ProtocolPromiseHandler,
    ) -> pair<__tree_iterator_a7fc, bool> {
        let mut parts = __tree_495b::__Cr___find_equal_isize_isize_ref_1944_7a5fe((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_05fb>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_495b::__construct_node_isize_ref_2b67((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_495b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_05fb, __tree_node_base_void_ptr>(
                    unique_ptr_0e3c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0e3c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a7fc, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a7fc::new_T(r), inserted)
    }
}

impl __tree_d519___emplace_unique_isize_ref_IntPtrConstant_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_isize_ref_isize_ref_IntPtrConstant_ptr_ref_cons(
        this: *const Self,
        __key: *const isize,
        __args2: *mut isize,
        __args2_3: *mut *mut IntPtrConstant,
    ) -> pair<__tree_iterator_4a4b, bool> {
        let mut parts = __tree_d519::__find_equal_isize((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4ae9>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d519::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_d519::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4ae9, __tree_node_base_void_ptr>(
                    unique_ptr_3936::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_3936::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_4a4b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_4a4b::new_T(r), inserted)
    }
}

impl __tree_51c6___emplace_unique_172d_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_pair_i32_String16_ref_piecewise_construct_t_ref_3f5c7(
        this: *const Self,
        __key: *const pair<i32, String16>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_pair_i32_String16_ref,
        __args2_4: *mut __Cr_tuple_39ed7<*mut f64>,
    ) -> pair<__tree_iterator_2192, bool> {
        let mut parts = __tree_51c6::__find_equal_pair_i32_String16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_51c6::__construct_node_1a19((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_51c6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f795::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f795::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2192, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2192::new_T(r), inserted)
    }
}

impl __tree_7a55___emplace_unique_e7e0_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_pair_i32_String16_ref_piecewise_construct_t_ref_6c235(
        this: *const Self,
        __key: *const pair<i32, String16>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_pair_i32_String16_ref,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9e58, bool> {
        let mut parts = __tree_7a55::__find_equal_pair_i32_String16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7a55::__construct_node_ef2b((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_7a55::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_905f_f905f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_905f_f905f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9e58, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9e58::new_T(r), inserted)
    }
}

impl __tree_3d9c___emplace_unique_pair_pair_isize_isize_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_pair_isize_isize_ref(
        this: *const Self,
        __key: *const pair<isize, isize>,
        __args2: *mut pair_const_pair_isize_isize_i32,
    ) -> pair<__tree_iterator_470e, bool> {
        let mut parts = __tree_3d9c::__find_equal_pair_isize_isize((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3d9c::__Cr___construct_node_T_2042_5c5b1((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_3d9c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_5eac::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_5eac::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_470e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_470e::new_T(r), inserted)
    }
}

impl __tree_c9f0___emplace_unique_6016_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_pair_usize_usize_ref_piecewise_construct_t_ref__7aeaf(
        this: *const Self,
        __key: *const pair<usize, usize>,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_pair_usize_usize_ref_ad768,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2d6, bool> {
        let mut parts = __tree_c9f0::__find_equal_pair_usize_usize_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c9f0::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_e6095(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_c9f0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_047b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_047b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a2d6, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a2d6::new_T(r), inserted)
    }
}

impl __tree_c9f0___emplace_unique_6b7a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_pair_usize_usize_ref_piecewise_construct_t_ref__29b5e(
        this: *const Self,
        __key: *const pair<usize, usize>,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_pair_usize_usize_ref_de7e6,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2d6, bool> {
        let mut parts = __tree_c9f0::__find_equal_pair_usize_usize_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c9f0::__construct_node_4615((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_c9f0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_047b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_047b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a2d6, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a2d6::new_T(r), inserted)
    }
}

impl __tree_41f9___emplace_unique_a1c7_Lambda_1078 {
    #[inline]
    pub unsafe fn call_pair_ParallelMove_ptr_ab7a_ref(
        this: *const Self,
        __key: *const pair<*mut ParallelMove, InstructionOperand>,
        __args2: *mut pair_fa6c,
    ) -> pair<__tree_iterator_a2d3, bool> {
        let mut parts = __tree_41f9::__find_equal_b9d0((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_41f9::__Cr___construct_node_T_2042_14ca7((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_41f9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_0eaf::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_0eaf::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a2d3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a2d3::new_T(r), inserted)
    }
}

impl __tree_d895___emplace_unique_5db1_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_20c4d(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_fd13, bool> {
        let mut parts = __tree_d895::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d895::__construct_node_0680((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_d895::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_426b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_426b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_fd13, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_fd13::new_T(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_pair_const_string_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_string_ref_const_640d3(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_2d39::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_2d39::__Cr___construct_node_pair_const_string_string_pair_const_string_string_ref_2042_b2e94(
                    (*this).this_,
                    __args2,
                );
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }

    #[inline]
    pub unsafe fn call_string_ref_pair_string_string_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_const_string,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_2d39::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_pair_string_string((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_6eee___emplace_unique_332f_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_cad12(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_846b, bool> {
        let mut parts = __tree_6eee::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6eee::__construct_node_1e54((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_6eee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f3c8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f3c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_846b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_846b::new_T(r), inserted)
    }
}

impl __tree_6fc1___emplace_unique_pair_string_OrderedStats_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_string_OrderedStats_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_OrderedStats,
    ) -> pair<__tree_iterator_d8a4, bool> {
        let mut parts = __tree_6fc1::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6fc1::__construct_node_pair_string_OrderedStats((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_6fc1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_73d9::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_73d9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d8a4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d8a4::new_T(r), inserted)
    }
}

impl __tree_d41f___emplace_unique_pair_string_PhaseStats_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_string_PhaseStats_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_PhaseStats,
    ) -> pair<__tree_iterator_e782, bool> {
        let mut parts = __tree_d41f::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d41f::__construct_node_pair_string_PhaseStats((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_d41f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_111b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_111b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e782, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e782::new_T(r), inserted)
    }
}

impl __tree_2817___emplace_unique_0aa3_Lambda_1078 {
    #[inline]
    pub unsafe fn call_tuple_SlotKind_i32_const_void_ptr_ref(
        this: *const Self,
        __key: *const tuple_SlotKind_i32_const_void_ptr,
        __args2: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) -> pair<__tree_iterator_432a, bool> {
        let mut parts = __tree_2817::__find_equal_90c1((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_73e4>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2817::__construct_node_aed8((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_2817::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_73e4, __tree_node_base_void_ptr>(
                    unique_ptr_6601::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_6601::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_432a, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_432a::new_T(r), inserted)
    }
}

impl __tree_cc9d___emplace_unique_u8_ref_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u8_ref(
        this: *const Self,
        __key: *const u8,
        __args2: *mut u8,
        __args2_3: *mut i32,
    ) -> pair<__tree_iterator_c9f6, bool> {
        let mut parts = __tree_cc9d::__Cr___find_equal_u8_u8_ref_1944_ebee6((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u8_u8_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_cc9d::__construct_node_u8_ref_i32((*this).this_, *__args2, *__args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_cc9d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u8_u8_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e32e::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_e32e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_c9f6, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_c9f6::new_T(r), inserted)
    }
}

impl __tree_a684___emplace_unique_e5ae_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_b9172(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_398c, bool> {
        let mut parts = __tree_a684::__Cr___find_equal_u32_ref_1944_af5cb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u32_bool_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a684::__construct_node_283b((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_a684::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_bool_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4861::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4861::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_398c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_398c::new_T(r), inserted)
    }
}

impl __tree_a684___emplace_unique_u32_ref_bool_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u32_ref_u32_ref_bool_ref_const(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
        __args2_3: *mut bool,
    ) -> pair<__tree_iterator_398c, bool> {
        let mut parts = __tree_a684::__Cr___find_equal_u32_ref_1944_af5cb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u32_bool_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a684::__Cr___construct_node_T_T_2042_71a7d((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_a684::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_bool_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4861::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4861::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_398c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_398c::new_T(r), inserted)
    }
}

impl __tree_cf6a___emplace_unique_8064_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_604cb(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_2329, bool> {
        let mut parts = __tree_cf6a::__Cr___find_equal_u32_ref_1944_c6163((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_cf6a::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_13201(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_cf6a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7662::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7662::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2329, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2329::new_T(r), inserted)
    }
}

impl __tree_1744___emplace_unique_10e3_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_a7b58(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut usize>,
    ) -> pair<__tree_iterator_8dfa, bool> {
        let mut parts = __tree_1744::__Cr___find_equal_u32_ref_1944_c6163((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_0f1e>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_1744::__construct_node_76cf((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_1744::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_0f1e, __tree_node_base_void_ptr>(
                    unique_ptr_477b::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_477b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_8dfa, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_8dfa::new_T(r), inserted)
    }
}

impl __tree_32b9___emplace_unique_5dc0_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_db05b(
        this: *const Self,
        __key: *const u32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ce59, bool> {
        let mut parts = __tree_32b9::__Cr___find_equal_u32_ref_1944_76ddb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u32_u32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_32b9::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_13193(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_32b9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_u32_void_ptr,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_8323_18323::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_8323_18323::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ce59, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ce59::new_T(r), inserted)
    }
}

impl __tree_4d58___emplace_unique_7c99_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_f4c3e(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5dd4, bool> {
        let mut parts = __tree_4d58::__Cr___find_equal_u32_ref_1944_949e5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4d58::__construct_node_bc93((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_4d58::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7944::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7944::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5dd4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5dd4::new_T(r), inserted)
    }
}

impl __tree_4d58___emplace_unique_u32_ref_8a1a_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u32_ref_u32_ref_Vector_InliningTree_ptr_ref_con(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
        __args2_3: *mut base_Vector_02473<*mut InliningTree>,
    ) -> pair<__tree_iterator_5dd4, bool> {
        let mut parts = __tree_4d58::__Cr___find_equal_u32_ref_1944_949e5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4d58::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_4d58::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7944::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7944::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5dd4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5dd4::new_T(r), inserted)
    }
}

impl __tree_f63c___emplace_unique_9fd9_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_8be60(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f943, bool> {
        let mut parts = __tree_f63c::__Cr___find_equal_u32_ref_1944_17a15((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3baf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f63c::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_bcae7(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_f63c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3baf, __tree_node_base_void_ptr>(
                    unique_ptr_c3a5::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_c3a5::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f943, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f943::new_T(r), inserted)
    }
}

impl __tree_3bfc___emplace_unique_u32_ref_845d_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_PersistentMap_Node_ptr_FieldInf_77c76(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
        __args2_3: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_d4f2, bool> {
        let mut parts = __tree_3bfc::__Cr___find_equal_u32_ref_1944_949e5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3bfc::__Cr___construct_node_T_T_2042_55b89((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_3bfc::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_6581::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_6581::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d4f2, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d4f2::new_T(r), inserted)
    }
}

impl __tree_3bfc___emplace_unique_u32_ref_2b5d_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_PersistentMap_Node_ptr_FieldInf_7bca4(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
        __args2_3: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_d4f2, bool> {
        let mut parts = __tree_3bfc::__Cr___find_equal_u32_ref_1944_949e5((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3bfc::__Cr___construct_node_T_T_2042_2b415((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_3bfc::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_6581::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_6581::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d4f2, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d4f2::new_T(r), inserted)
    }
}

impl __tree_f9f2___emplace_unique_u32_ref_Uint32Constant_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u32_ref_u32_ref_Uint32Constant_ptr_ref_const(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
        __args2_3: *mut *mut Uint32Constant,
    ) -> pair<__tree_iterator_8364, bool> {
        let mut parts = __tree_f9f2::__Cr___find_equal_u32_ref_1944_17a15((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_36ca>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f9f2::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_f9f2::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_36ca, __tree_node_base_void_ptr>(
                    unique_ptr_b471::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_b471::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_8364, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_8364::new_T(r), inserted)
    }
}

impl __tree_4e81___emplace_unique_u32_ref_Zone_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u32_ref_u32_ref_Zone_ptr_ref_const(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
        __args2_3: *mut *mut Zone,
    ) -> pair<__tree_iterator_0d40, bool> {
        let mut parts = __tree_4e81::__Cr___find_equal_u32_ref_1944_af5cb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97ae>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4e81::__construct_node_u32_ref_Zone_ptr_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_4e81::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_97ae, __tree_node_base_void_ptr>(
                    unique_ptr_bd73::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_bd73::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_0d40, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_0d40::new_T(r), inserted)
    }
}

impl __tree_c4d6___emplace_unique_pair_u32_NameMap_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u32_ref_pair_u32_NameMap_ref_const(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair_const_u32_NameMap,
    ) -> pair<__tree_iterator_2812, bool> {
        let mut parts = __tree_c4d6::__Cr___find_equal_u32_ref_1944_c6163((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c4d6::__construct_node_pair_u32_NameMap((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_c4d6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_b46c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_b46c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2812, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2812::new_T(r), inserted)
    }
}

impl __tree_a9e4___emplace_unique_b5b3_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_usize_6e67_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair_const_usize_0dee,
    ) -> pair<__tree_iterator_2f82, bool> {
        let mut parts = __tree_a9e4::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a9e4::__Cr___construct_node_T_2042_5c5b1((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_a9e4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_d73f_6d73f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_d73f_6d73f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2f82, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2f82::new_T(r), inserted)
    }
}

impl __tree_3988___emplace_unique_usize_ref_72c2_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_usize_ref_unique_ptr_AllocationNode_r(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut unique_ptr_AllocationNode,
    ) -> pair<__tree_iterator_5a2f, bool> {
        let mut parts = __tree_3988::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_43a7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3988::__Cr___construct_node_T_T_2042_3f911((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_3988::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_43a7, __tree_node_base_void_ptr>(
                    unique_ptr_1365::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_1365::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5a2f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5a2f::new_T(r), inserted)
    }
}

impl __tree_0adf___emplace_unique_9f58_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_34207(
        this: *const Self,
        __key: *const usize,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const usize>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e9f8, bool> {
        let mut parts = __tree_0adf::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_usize_u32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0adf::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_e6095(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_0adf::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_usize_u32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_778c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_778c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e9f8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e9f8::new_T(r), inserted)
    }
}

impl __tree_e684___emplace_unique_usize_ref_usize_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_usize_ref_usize_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut usize,
    ) -> pair<__tree_iterator_8c32, bool> {
        let mut parts = __tree_e684::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5714>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e684::__Cr___construct_node_T_T_2042_fcdc5((*this).this_, *__args2, *__args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_e684::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_5714, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_9ae0_79ae0::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_9ae0_79ae0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_8c32, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_8c32::new_T(r), inserted)
    }
}

impl __tree_0e2a___emplace_unique_pair_const_usize_RangeStack_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_const_usize_RangeStack_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, AddressToTraceMap_RangeStack>,
    ) -> pair<__tree_iterator_401f, bool> {
        let mut parts = __tree_0e2a::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_66eb>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0e2a::__Cr___construct_node_T_2042_3de17((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_0e2a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_66eb, __tree_node_base_void_ptr>(
                    unique_ptr_b3ae::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_b3ae::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_401f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_401f::new_T(r), inserted)
    }
}

impl __tree_ca2a___emplace_unique_usize_ref_JitAllocation_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_usize_ref_JitAllocation_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut ThreadIsolation_JitAllocation,
    ) -> pair<__tree_iterator_a99e, bool> {
        let mut parts = __tree_ca2a::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_ca2a::__construct_node_usize_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_ca2a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                    unique_ptr_85d2::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_85d2::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a99e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a99e::new_T(r), inserted)
    }
}

impl __tree_a883___emplace_unique_pair_const_usize_WasmCodePointer_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_const_usize_WasmCodePointer_ref_(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, WasmCodePointer>,
    ) -> pair<__tree_iterator_21be, bool> {
        let mut parts = __tree_a883::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c255>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a883::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_a883::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c255, __tree_node_base_void_ptr>(
                    unique_ptr_25a2::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_25a2::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_21be, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_21be::new_T(r), inserted)
    }
}

impl __tree_c0e8___emplace_unique_2b65_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_piecewise_construct_t_ref_tuple_6724a(
        this: *const Self,
        __key: *const *mut Isolate,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5bfd, bool> {
        let mut parts = __tree_c0e8::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c0e8::__construct_node_e50d((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_c0e8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_33c8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_33c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5bfd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5bfd::new_T(r), inserted)
    }
}

impl __tree_c0e8___emplace_unique_859f_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref(
        this: *const Self,
        __key: *const *mut Isolate,
        __args2: *mut pair_Isolate_ptr_3e0a,
    ) -> pair<__tree_iterator_5bfd, bool> {
        let mut parts = __tree_c0e8::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c0e8::__construct_node_811b((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_c0e8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_33c8::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_33c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5bfd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5bfd::new_T(r), inserted)
    }
}

impl __tree_a276___emplace_unique_76fe_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_piecewise_construct_t_ref_tuple_77bba(
        this: *const Self,
        __key: *const *mut Isolate,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ba7b, bool> {
        let mut parts = __tree_a276::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_adf4>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a276::__construct_node_fdf2((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_a276::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_adf4, __tree_node_base_void_ptr>(
                    unique_ptr_9537::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_9537::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ba7b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ba7b::new_T(r), inserted)
    }
}

impl __tree_72db___emplace_unique_77b6_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Label_ptr_ref(
        this: *const Self,
        __key: *const *mut Label,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Label>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_db61, bool> {
        let mut parts = __tree_72db::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_651f>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_72db::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_b7263(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_72db::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_651f, __tree_node_base_void_ptr>(
                    unique_ptr_5875::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5875::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_db61, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_db61::new_T(r), inserted)
    }
}

impl __tree_10dd___emplace_unique_RootIndex_ref_39aa_Lambda_1078 {
    #[inline]
    pub unsafe fn call_RootIndex_ref(
        this: *const Self,
        __key: *const RootIndex,
        __args2: *mut RootIndex,
        __args2_3: *mut *mut RootConstant,
    ) -> pair<__tree_iterator_7fcd, bool> {
        let mut parts = __tree_10dd::__find_equal_RootIndex((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_44d3>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_10dd::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_10dd::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_44d3, __tree_node_base_void_ptr>(
                    unique_ptr_0a24::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0a24::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7fcd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7fcd::new_T(r), inserted)
    }
}

impl __tree_4b89___emplace_unique_7402_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref(
        this: *const Self,
        __key: *const Tagged_Smi,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const Tagged_Smi>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_26cf, bool> {
        let mut parts = __tree_4b89::__find_equal_Tagged_Smi((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_954c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4b89::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_cbed7(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_4b89::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_954c, __tree_node_base_void_ptr>(
                    unique_ptr_d0c5::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d0c5::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_26cf, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_26cf::new_T(r), inserted)
    }
}

impl __tree_4b89___emplace_unique_Tagged_Smi_ref_u32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref(
        this: *const Self,
        __key: *const Tagged_Smi,
        __args2: *mut Tagged_Smi,
        __args2_3: *mut u32,
    ) -> pair<__tree_iterator_26cf, bool> {
        let mut parts = __tree_4b89::__find_equal_Tagged_Smi((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_954c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4b89::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_4b89::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_954c, __tree_node_base_void_ptr>(
                    unique_ptr_d0c5::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d0c5::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_26cf, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_26cf::new_T(r), inserted)
    }
}

impl __tree_7884___emplace_unique_pair_Zone_ptr_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Zone_ptr_ref(
        this: *const Self,
        __key: *const *mut Zone,
        __args2: *mut pair<*mut Zone, usize>,
    ) -> pair<__tree_iterator_cf5f, bool> {
        let mut parts = __tree_7884::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_73f1>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7884::__Cr___construct_node_T_2042_dbad1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_7884::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_73f1, __tree_node_base_void_ptr>(
                    unique_ptr_34c8::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_34c8::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_cf5f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_cf5f::new_T(r), inserted)
    }
}

impl __tree_44a0___emplace_unique_MoveKey_ref_Dummy_Lambda_1078 {
    #[inline]
    pub unsafe fn call_MoveKey_ref_MoveKey_ref_Dummy_ref_const(
        this: *const Self,
        __key: *const MoveKey,
        __args2: *mut MoveKey,
        __args2_3: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> pair<__tree_iterator_e836, bool> {
        let mut parts = __tree_44a0::__find_equal_MoveKey_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ba8e>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_44a0::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_44a0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_ba8e, __tree_node_base_void_ptr>(
                    unique_ptr_3180::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_3180::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e836, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e836::new_T(r), inserted)
    }
}

impl __tree_6abb___emplace_unique_MoveKey_ref_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_MoveKey_ref_MoveKey_ref_i32_ref_const(
        this: *const Self,
        __key: *const MoveKey,
        __args2: *mut MoveKey,
        __args2_3: *mut i32,
    ) -> pair<__tree_iterator_2e03, bool> {
        let mut parts = __tree_6abb::__find_equal_MoveKey_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5e68>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6abb::__construct_node_MoveKey_ref_i32((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_6abb::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_5e68, __tree_node_base_void_ptr>(
                    unique_ptr_759b::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_759b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_2e03, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_2e03::new_T(r), inserted)
    }
}

impl __tree_a94c___emplace_unique_73f9_Lambda_1078 {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ref(
        this: *const Self,
        __key: *const *mut BasicBlock,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut BasicBlock>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9571, bool> {
        let mut parts = __tree_a94c::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a021>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_a94c::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_c9ead(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_a94c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a021, __tree_node_base_void_ptr>(
                    unique_ptr_3498::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_3498::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9571, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9571::new_T(r), inserted)
    }
}

impl __tree_5517___emplace_unique_a45e_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Impl_ptr_ref_piecewise_construct_t_ref_tuple_Im_59861(
        this: *const Self,
        __key: *const *mut CodeAssemblerVariable_Impl,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut CodeAssemblerVariable_Impl>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_6f39, bool> {
        let mut parts = __tree_5517::__find_equal_Impl_ptr_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3428>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5517::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_b7263(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_5517::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3428, __tree_node_base_void_ptr>(
                    unique_ptr_fae6::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_fae6::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6f39, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6f39::new_T(r), inserted)
    }
}

impl __tree_4858___emplace_unique_39ec_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Impl_ptr_ref_piecewise_construct_t_ref_tuple_Im_a7a6d(
        this: *const Self,
        __key: *const *mut CodeAssemblerVariable_Impl,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut CodeAssemblerVariable_Impl>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_bb2d, bool> {
        let mut parts = __tree_4858::__find_equal_Impl_ptr_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bd7b>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4858::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_52ed3(
                (*this).this_,
                *__args2,
                *__args2_3,
                *__args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_4858::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_bd7b, __tree_node_base_void_ptr>(
                    unique_ptr_f3ae::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_f3ae::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_bb2d, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_bb2d::new_T(r), inserted)
    }
}

impl __tree_22e9___emplace_unique_9976_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref_pair_1e97_ref_const(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair<__tree_iterator_02cb, bool> {
        let mut parts = __tree_22e9::__find_equal_InstructionOperand_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_084e>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_22e9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_22e9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                    unique_ptr_1716::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_1716::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_02cb, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_02cb::new_T(r), inserted)
    }
}

impl __tree_22e9___emplace_unique_1746_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const InstructionOperand>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_02cb, bool> {
        let mut parts = __tree_22e9::__find_equal_InstructionOperand_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_084e>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_22e9::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_c9ead(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_22e9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                    unique_ptr_1716::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_1716::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_02cb, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_02cb::new_T(r), inserted)
    }
}

impl __tree_60ba___emplace_unique_f79f_Lambda_1078 {
    #[inline]
    pub unsafe fn call_MapRef_ref(
        this: *const Self,
        __key: *const MapRef,
        __args2: *mut pair_const_MapRef_ZoneVector_MapRef,
    ) -> pair<__tree_iterator_41b7, bool> {
        let mut parts = __tree_60ba::__find_equal_MapRef((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_60ba::__Cr___construct_node_T_2042_5b31d((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_60ba::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_b35b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_b35b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_41b7, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_41b7::new_T(r), inserted)
    }
}

impl __tree_d801___emplace_unique_10c2_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_piecewise_construct_t_ref_tuple_No_e923b(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_85ef, bool> {
        let mut parts = __tree_d801::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d801::__construct_node_8628((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_d801::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        __value_type_Node_ptr_ZoneCompactSet_MapRef,
                        pair_Node_ptr_ZoneCompactSet_MapRef,
                    >,
                    __tree_node_base_void_ptr,
                >(unique_ptr_9452::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_9452::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_85ef, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_85ef::new_T(r), inserted)
    }
}

impl __tree_60fd___emplace_unique_4ba7_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Node_ptr_ref_pair_const_Node_ptr_e8ba_ref_const(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut pair_const_Node_ptr_e8ba,
    ) -> pair<__tree_iterator_145d, bool> {
        let mut parts = __tree_60fd::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_60fd::__Cr___construct_node_T_2042_5b31d((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_60fd::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_ea6c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_ea6c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_145d, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_145d::new_T(r), inserted)
    }
}

impl __tree_52ea___emplace_unique_e2f4_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_piecewise_construct_t_ref_tuple_No_043b7(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e97e, bool> {
        let mut parts = __tree_52ea::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f711>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_52ea::__construct_node_459e((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_52ea::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f711, __tree_node_base_void_ptr>(
                    unique_ptr_faec::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_faec::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e97e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e97e::new_T(r), inserted)
    }
}

impl __tree_52ea___emplace_unique_pair_Node_ptr_FieldInfo_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Node_ptr_ref_pair_Node_ptr_FieldInfo_ref_const(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_e97e, bool> {
        let mut parts = __tree_52ea::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f711>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_52ea::__Cr___construct_node_T_2042_14ca7((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_52ea::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f711, __tree_node_base_void_ptr>(
                    unique_ptr_faec::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_faec::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e97e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e97e::new_T(r), inserted)
    }
}

impl __tree_52ea___emplace_unique_f63e_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Node_ptr_ref_pair_const_Node_ptr_FieldInfo_ref_(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_e97e, bool> {
        let mut parts = __tree_52ea::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f711>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_52ea::__Cr___construct_node_T_2042_5884d((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_52ea::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f711, __tree_node_base_void_ptr>(
                    unique_ptr_faec::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_faec::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e97e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e97e::new_T(r), inserted)
    }
}

impl __tree_6b46___emplace_unique_Node_ptr_ref_2044_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_PersistentMap_Node_pt_6abd1(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut *mut Node,
        __args2_3: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_7e95, bool> {
        let mut parts = __tree_6b46::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6b46::__Cr___construct_node_T_T_2042_2b415((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_6b46::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_b5a4::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_b5a4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7e95, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7e95::new_T(r), inserted)
    }
}

impl __tree_6b46___emplace_unique_Node_ptr_ref_3f03_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_PersistentMap_Node_pt_5f53c(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *const *mut Node,
        __args2_3: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair<__tree_iterator_7e95, bool> {
        let mut parts = __tree_6b46::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6b46::__Cr___construct_node_T_T_2042_55b89((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_6b46::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_b5a4::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_b5a4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7e95, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7e95::new_T(r), inserted)
    }
}

impl __tree_e066___emplace_unique_7308_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_RpoNumber_ref_piecewise_construct_t_ref_tuple_R_0b6f6(
        this: *const Self,
        __key: *const RpoNumber,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut RpoNumber>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_0e90, bool> {
        let mut parts = __tree_e066::__find_equal_RpoNumber_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d317>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e066::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_bcae7(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_e066::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_d317, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_4b0b_34b0b::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_4b0b_34b0b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_0e90, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_0e90::new_T(r), inserted)
    }
}

impl __tree_dd07___emplace_unique_97df_Lambda_1078 {
    #[inline]
    pub unsafe fn call_TopLevelLiveRange_ptr_ref(
        this: *const Self,
        __key: *const *mut TopLevelLiveRange,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> pair<__tree_iterator_1ac4, bool> {
        let mut parts = __tree_dd07::__find_equal_TopLevelLiveRange_ptr((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b09d>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dd07::__construct_node_2953((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_dd07::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b09d, __tree_node_base_void_ptr>(
                    unique_ptr_d557::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d557::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1ac4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1ac4::new_T(r), inserted)
    }
}

impl __tree_dd07___emplace_unique_4c3b_Lambda_1078 {
    #[inline]
    pub unsafe fn call_TopLevelLiveRange_ptr_ref(
        this: *const Self,
        __key: *const *mut TopLevelLiveRange,
        __args2: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    ) -> pair<__tree_iterator_1ac4, bool> {
        let mut parts = __tree_dd07::__find_equal_TopLevelLiveRange_ptr((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b09d>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dd07::__construct_node_5296((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_dd07::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b09d, __tree_node_base_void_ptr>(
                    unique_ptr_d557::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d557::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1ac4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1ac4::new_T(r), inserted)
    }
}

impl __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_b6845 {
    #[inline]
    pub unsafe fn __Cr_call_Variable_ref_Variable_ref_Node_ptr_ref_const_0ec57(
        this: *const Self,
        __key: *const Variable,
        __args2: *const Variable,
        __args2_3: *const *mut Node,
    ) -> pair<__tree_iterator_5d4c, bool> {
        let mut parts = __tree_af6c::__find_equal_Variable((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1af7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_af6c::__Cr___construct_node_T_T_2042_2a17b((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_af6c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1af7, __tree_node_base_void_ptr>(
                    unique_ptr_44a9::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_44a9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5d4c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5d4c::new_T(r), inserted)
    }
}

impl __Cr___tree_af6c___emplace_unique_Variable_ref_Node_ptr_ref_Lambda_1078_f1243 {
    #[inline]
    pub unsafe fn __Cr_call_Variable_ref_Variable_ref_Node_ptr_ref_const_4197d(
        this: *const Self,
        __key: *const Variable,
        __args2: *mut Variable,
        __args2_3: *mut *mut Node,
    ) -> pair<__tree_iterator_5d4c, bool> {
        let mut parts = __tree_af6c::__find_equal_Variable((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1af7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_af6c::__Cr___construct_node_T_T_2042_8aed1((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_af6c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1af7, __tree_node_base_void_ptr>(
                    unique_ptr_44a9::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_44a9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5d4c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5d4c::new_T(r), inserted)
    }
}

impl __tree_141c___emplace_unique_82d9_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_piecewise_construct_t_ref_tuple_OpI_73e36(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_6757, bool> {
        let mut parts = __tree_141c::__Cr___find_equal_OpIndex_OpIndex_ref_1944_439a2((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_141c::__construct_node_0f0b((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_141c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_817c, __tree_node_base_void_ptr>(
                    unique_ptr_cd51::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_cd51::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6757, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6757::new_T(r), inserted)
    }
}

impl __tree_141c___emplace_unique_pair_const_OpIndex_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call_OpIndex_ref_pair_const_OpIndex_usize_ref_const(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *mut pair<OpIndex, usize>,
    ) -> pair<__tree_iterator_6757, bool> {
        let mut parts = __tree_141c::__Cr___find_equal_OpIndex_OpIndex_ref_1944_439a2((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_817c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_141c::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_141c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_817c, __tree_node_base_void_ptr>(
                    unique_ptr_cd51::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_cd51::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6757, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6757::new_T(r), inserted)
    }
}

impl __tree_e08b___emplace_unique_f21e_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_piecewise_construct_t_ref_tuple_OpI_f3a64(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_96fd, bool> {
        let mut parts = __tree_e08b::__Cr___find_equal_OpIndex_OpIndex_ref_1944_5c316((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97bc>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e08b::__construct_node_7db3((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_e08b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_97bc, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_794c_e794c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_794c_e794c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_96fd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_96fd::new_T(r), inserted)
    }
}

impl __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_pair_const_OpIndex_OpIndex_ref_cons_c0764(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const pair<OpIndex, OpIndex>,
    ) -> pair<__tree_iterator_3734, bool> {
        let mut parts = __tree_7e15::__Cr___find_equal_OpIndex_OpIndex_ref_1944_d8504((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bc6c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7e15::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_7e15::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_bc6c, __tree_node_base_void_ptr>(
                    unique_ptr_f40c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_f40c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3734, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3734::new_T(r), inserted)
    }
}

impl __tree_7e15___emplace_unique_c4b2_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_piecewise_construct_t_ref_tuple_OpI_516a5(
        this: *const Self,
        __key: *const OpIndex,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3734, bool> {
        let mut parts = __tree_7e15::__Cr___find_equal_OpIndex_OpIndex_ref_1944_d8504((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bc6c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7e15::__construct_node_5e8d((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_7e15::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_bc6c, __tree_node_base_void_ptr>(
                    unique_ptr_f40c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_f40c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3734, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3734::new_T(r), inserted)
    }
}

impl __tree_7e15___emplace_unique_pair_const_OpIndex_OpIndex_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_pair_const_OpIndex_OpIndex_ref_cons_d0bfe(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *mut pair<OpIndex, OpIndex>,
    ) -> pair<__tree_iterator_3734, bool> {
        let mut parts = __tree_7e15::__Cr___find_equal_OpIndex_OpIndex_ref_1944_d8504((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_bc6c>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7e15::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_7e15::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_bc6c, __tree_node_base_void_ptr>(
                    unique_ptr_f40c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_f40c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3734, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3734::new_T(r), inserted)
    }
}

impl __tree_b11a___emplace_unique_9e2a_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InlinedAllocation_ptr_ref(
        this: *const Self,
        __key: *const *mut InlinedAllocation,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut *mut Zone>,
    ) -> pair<__tree_iterator_3dda, bool> {
        let mut parts = __tree_b11a::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4a0d>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b11a::__construct_node_2b44((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b11a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4a0d, __tree_node_base_void_ptr>(
                    unique_ptr_d6de::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d6de::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3dda, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3dda::new_T(r), inserted)
    }
}

impl __tree_b11a___emplace_unique_1803_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InlinedAllocation_ptr_ref(
        this: *const Self,
        __key: *const *mut InlinedAllocation,
        __args2: *mut *mut InlinedAllocation,
        __args2_3: *mut *mut Zone,
    ) -> pair<__tree_iterator_3dda, bool> {
        let mut parts = __tree_b11a::__Cr___find_equal_T_1944_245dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4a0d>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b11a::__construct_node_8b58((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_b11a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4a0d, __tree_node_base_void_ptr>(
                    unique_ptr_d6de::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d6de::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3dda, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3dda::new_T(r), inserted)
    }
}

impl __tree_02d0___emplace_unique_ValueNode_ptr_ref_NodeUse_Lambda_1078 {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ref(
        this: *const Self,
        __key: *const *mut ValueNode,
        __args2: *mut *mut ValueNode,
        __args2_3: *mut LiveRangeAndNextUseProcessor_NodeUse,
    ) -> pair<__tree_iterator_6baa, bool> {
        let mut parts = __tree_02d0::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d314>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_02d0::__Cr___construct_node_T_T_2042_fcdc5((*this).this_, *__args2, *__args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_02d0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_d314, __tree_node_base_void_ptr>(
                    unique_ptr_5f82::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5f82::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6baa, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6baa::new_T(r), inserted)
    }
}

impl __tree_697a___emplace_unique_Key_ref_bc02_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Key_ref_Key_ref_optional_weak_ptr_NativeModule_(
        this: *const Self,
        __key: *const NativeModuleCache_Key,
        __args2: *const NativeModuleCache_Key,
        __args2_3: *mut optional_weak_ptr_NativeModule,
    ) -> pair<__tree_iterator_4a96, bool> {
        let mut parts = __tree_697a::__Cr___find_equal_Key_Key_ref_1944_ee0e6((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_697a::__construct_node_Key_ref_44f5((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_697a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_e851, __tree_node_base_void_ptr>(
                    unique_ptr_0dca::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0dca::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_4a96, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_4a96::new_T(r), inserted)
    }
}

impl __tree_697a___emplace_unique_Key_ref_nullopt_t_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Key_ref_Key_ref_nullopt_t_ref_const(
        this: *const Self,
        __key: *const NativeModuleCache_Key,
        __args2: *mut NativeModuleCache_Key,
        __args2_3: *const nullopt_t,
    ) -> pair<__tree_iterator_4a96, bool> {
        let mut parts = __tree_697a::__Cr___find_equal_Key_Key_ref_1944_ee0e6((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_697a::__construct_node_Key_ref_nullopt_t_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_697a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_e851, __tree_node_base_void_ptr>(
                    unique_ptr_0dca::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0dca::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_4a96, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_4a96::new_T(r), inserted)
    }
}

impl __tree_9bbe___emplace_unique_5e26_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_String16_ref_piecewise_construct_t_ref_tuple_St_9d6e6(
        this: *const Self,
        __key: *const String16,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const String16>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ff84, bool> {
        let mut parts = __tree_9bbe::__find_equal_String16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b6a4>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_9bbe::__construct_node_cad3((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_9bbe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b6a4, __tree_node_base_void_ptr>(
                    unique_ptr_67ac::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_67ac::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ff84, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ff84::new_T(r), inserted)
    }
}

impl __tree_0a02___emplace_unique_String16_ref_unique_ptr_Location_Lambda_1078 {
    #[inline]
    pub unsafe fn call_String16_ref(
        this: *const Self,
        __key: *const String16,
        __args2: *const String16,
        __args2_3: *mut unique_ptr_Location,
    ) -> pair<__tree_iterator_178d, bool> {
        let mut parts = __tree_0a02::__find_equal_String16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_2b94>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_0a02::__construct_node_String16_ref_unique_ptr_Location((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_0a02::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_2b94, __tree_node_base_void_ptr>(
                    unique_ptr_2497::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_2497::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_178d, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_178d::new_T(r), inserted)
    }
}

impl __tree_5132___emplace_unique_d98d_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_String16_ref_piecewise_construct_t_ref_tuple_St_4d3e6(
        this: *const Self,
        __key: *const String16,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const String16>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_48e7, bool> {
        let mut parts = __tree_5132::__find_equal_String16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3e1f>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5132::__construct_node_ec1b((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_5132::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3e1f, __tree_node_base_void_ptr>(
                    unique_ptr_b0cd::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_b0cd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_48e7, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_48e7::new_T(r), inserted)
    }
}

impl __tree_string_f36e___emplace_unique_string_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_f0ec2(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut parts = __tree_string_f36e::__Cr___find_equal_string_ref_1944_8ac23((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_string_f36e::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_23fa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_string_d3f1, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_string_d3f1::new_T(r),
            inserted,
        )
    }
}

impl __tree_string_f36e___emplace_unique_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_71631(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut parts = __tree_string_f36e::__Cr___find_equal_string_ref_1944_8ac23((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_string_f36e::__Cr___construct_node_string_ref_2042_c50cb((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_23fa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_string_d3f1, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_string_d3f1::new_T(r),
            inserted,
        )
    }
}

impl __tree_40f9___emplace_unique_tuple_ValueNode_ptr_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        this: *const Self,
        __key: *const tuple_ValueNode_ptr_i32,
        __args2: *const tuple_ValueNode_ptr_i32,
    ) -> pair<__tree_iterator_d627, bool> {
        let mut parts = __tree_40f9::__find_equal_tuple_ValueNode_ptr_i32((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_40f9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_40f9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_2770::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_2770::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d627, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d627::new_T(r), inserted)
    }
}

impl __tree_u32_less_u32_allocator_u32___emplace_unique_u32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_5e1d5(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
    ) -> pair<__tree_iterator_u32_7c70, bool> {
        let mut parts = __tree_u32_less_u32_allocator_u32::__find_equal_u32((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_u32_less_u32_allocator_u32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_u32_less_u32_allocator_u32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_node_base_void_ptr>(
                    unique_ptr_7285::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_7285::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u32_7c70, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u32_7c70::new_T(r), inserted)
    }
}

impl __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_aedb6(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
    ) -> pair<__tree_iterator_u32_7c70, bool> {
        let mut parts = __tree_u32_less_u32_ZoneAllocator_u32::__find_equal_u32((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_u32_less_u32_ZoneAllocator_u32::__Cr___construct_node_T_2042_28a87((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_u32_less_u32_ZoneAllocator_u32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_node_base_void_ptr>(
                    unique_ptr_0c3a::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0c3a::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u32_7c70, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u32_7c70::new_T(r), inserted)
    }
}

impl __tree_u32_less_u32_ZoneAllocator_u32___emplace_unique_u32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_2430f(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
    ) -> pair<__tree_iterator_u32_7c70, bool> {
        let mut parts = __tree_u32_less_u32_ZoneAllocator_u32::__find_equal_u32((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_u32_less_u32_ZoneAllocator_u32::__Cr___construct_node_T_2042_d95b9((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_u32_less_u32_ZoneAllocator_u32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_node_base_void_ptr>(
                    unique_ptr_0c3a::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0c3a::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u32_7c70, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u32_7c70::new_T(r), inserted)
    }
}

impl __tree_usize_less_usize_allocator_usize___emplace_unique_usize_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_c227e(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
    ) -> pair<__tree_iterator_usize_c8e3, bool> {
        let mut parts =
            __tree_usize_less_usize_allocator_usize::__Cr___find_equal_usize_ref_1944_45287((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<usize, usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_usize_less_usize_allocator_usize::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_usize_less_usize_allocator_usize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<usize, usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_242f::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_242f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_usize_c8e3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_usize_c8e3::new_T(r), inserted)
    }
}

impl __tree_Builtin_262a___emplace_unique_Builtin_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Builtin_ref(
        this: *const Self,
        __key: *const Builtin,
        __args2: *mut Builtin,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        let mut parts = __tree_i32_less_i32_allocator_i32::__find_equal_Builtin((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_i32_less_i32_allocator_i32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_8cd4::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_8cd4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i32_4dcd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i32_4dcd::new_T(r), inserted)
    }
}

impl __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_ElementsKind_ref_ElementsKind_ref_const_e9d5f(
        this: *const Self,
        __key: *const ElementsKind,
        __args2: *const ElementsKind,
    ) -> pair<__tree_iterator_u8_07f8, bool> {
        let mut parts = __tree_u8_less_u8_allocator_u8::__find_equal_ElementsKind((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<u8>>(
            *child,
        );
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_u8_less_u8_allocator_u8::__Cr___construct_node_T_2042_db0f1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_u8_less_u8_allocator_u8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_node_base_void_ptr>(
                    unique_ptr_9a34::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_9a34::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u8_07f8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u8_07f8::new_T(r), inserted)
    }
}

impl __tree_ElementsKind_2161___emplace_unique_ElementsKind_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_ElementsKind_ref_ElementsKind_ref_const_5e32e(
        this: *const Self,
        __key: *const ElementsKind,
        __args2: *mut ElementsKind,
    ) -> pair<__tree_iterator_u8_07f8, bool> {
        let mut parts = __tree_u8_less_u8_allocator_u8::__find_equal_ElementsKind((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<u8>>(
            *child,
        );
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_u8_less_u8_allocator_u8::__Cr___construct_node_T_2042_db0f1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_u8_less_u8_allocator_u8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_node_base_void_ptr>(
                    unique_ptr_9a34::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_9a34::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u8_07f8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u8_07f8::new_T(r), inserted)
    }
}

impl __tree_165f___emplace_unique_Handle_SourceTextModule_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Handle_SourceTextModule_ref(
        this: *const Self,
        __key: *const Handle<SourceTextModule>,
        __args2: *mut Handle<SourceTextModule>,
    ) -> pair<__tree_iterator_232b, bool> {
        let mut parts = __tree_165f::__find_equal_Handle_SourceTextModule((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_Handle_SourceTextModule_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_165f::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_165f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_Handle_SourceTextModule_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_62dd::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_62dd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_232b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_232b::new_T(r), inserted)
    }
}

impl __tree_16d0___emplace_unique_Tagged_AccessorPair_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Tagged_AccessorPair_ref(
        this: *const Self,
        __key: *const internal_Tagged_c3d49<AccessorPair>,
        __args2: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> pair<__tree_iterator_1e46, bool> {
        let mut parts = __tree_16d0::__find_equal_Tagged_AccessorPair((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_Tagged_AccessorPair_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_16d0::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_16d0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_Tagged_AccessorPair_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f54d::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f54d::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1e46, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1e46::new_T(r), inserted)
    }
}

impl __tree_Impl_ptr_1fa0___emplace_unique_Impl_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Impl_ptr_ref(
        this: *const Self,
        __key: *const *mut CodeAssemblerVariable_Impl,
        __args2: *const *mut CodeAssemblerVariable_Impl,
    ) -> pair<__tree_iterator_Impl_ptr_3381, bool> {
        let mut parts = __tree_Impl_ptr_1fa0::__find_equal_Impl_ptr((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_Impl_ptr_1fa0::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_Impl_ptr_1fa0::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f7b4::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f7b4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_Impl_ptr_3381, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_Impl_ptr_3381::new_T(r),
            inserted,
        )
    }
}

impl __tree_d3a8___emplace_unique_InstructionOperand_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_InstructionOperand_ref_InstructionOperand_ref_c_b727d(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *const InstructionOperand,
    ) -> pair<__tree_iterator_9011, bool> {
        let mut parts = __tree_d3a8::__find_equal_InstructionOperand((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_d3a8::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_d3a8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d5b1::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_d5b1::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9011, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9011::new_T(r), inserted)
    }
}

impl __tree_Candidate_5708___emplace_unique_Candidate_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Candidate_ref(
        this: *const Self,
        __key: *const JSInliningHeuristic_Candidate,
        __args2: *const JSInliningHeuristic_Candidate,
    ) -> pair<__tree_iterator_Candidate_b7bf, bool> {
        let mut parts = __tree_Candidate_5708::__find_equal_Candidate((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_Candidate_5708::__Cr___construct_node_T_2042_25e71((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_Candidate_5708::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e039::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_e039::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_Candidate_b7bf, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_Candidate_b7bf::new_T(r),
            inserted,
        )
    }
}

impl __tree_RpoNumber_ec60___emplace_unique_RpoNumber_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_RpoNumber_ref_RpoNumber_ref_const_82748(
        this: *const Self,
        __key: *const RpoNumber,
        __args2: *mut RpoNumber,
    ) -> pair<__tree_iterator_RpoNumber_347c, bool> {
        let mut parts = __tree_RpoNumber_ec60::__find_equal_RpoNumber((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RpoNumber>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_RpoNumber_ec60::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_RpoNumber_ec60::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<RpoNumber>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_6bcb::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_6bcb::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_RpoNumber_347c, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_RpoNumber_347c::new_T(r),
            inserted,
        )
    }
}

impl __tree_RpoNumber_b1c7___emplace_unique_RpoNumber_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_RpoNumber_ref_RpoNumber_ref_const_3fa51(
        this: *const Self,
        __key: *const RpoNumber,
        __args2: *const RpoNumber,
    ) -> pair<__tree_iterator_RpoNumber_347c, bool> {
        let mut parts = __tree_RpoNumber_b1c7::__find_equal_RpoNumber((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RpoNumber>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_RpoNumber_b1c7::__Cr___construct_node_T_2042_28a87((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_RpoNumber_b1c7::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<RpoNumber>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7f10::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7f10::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_RpoNumber_347c, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_RpoNumber_347c::new_T(r),
            inserted,
        )
    }
}

impl __tree_OpIndex_3013___emplace_unique_OpIndex_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_OpIndex_ref_const_7dd69(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
        let mut parts = __tree_OpIndex_3013::__Cr___find_equal_OpIndex_OpIndex_ref_1944_a23ae((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<OpIndex>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_OpIndex_3013::__Cr___construct_node_T_2042_28a87((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_OpIndex_3013::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<OpIndex>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7df9::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7df9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_OpIndex_7dd7, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_OpIndex_7dd7::new_T(r),
            inserted,
        )
    }
}

impl __tree_c6c1___emplace_unique_StoreLoadInfo_StoreOp_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_StoreLoadInfo_StoreOp_ref(
        this: *const Self,
        __key: *const StoreLoadInfo<StoreOp>,
        __args2: *const StoreLoadInfo<StoreOp>,
    ) -> pair<__tree_iterator_cf3d, bool> {
        let mut parts = __tree_c6c1::__find_equal_StoreLoadInfo_StoreOp((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_StoreLoadInfo_StoreOp_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c6c1::__Cr___construct_node_T_2042_25e71((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_c6c1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_StoreLoadInfo_StoreOp_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_7e73::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_7e73::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_cf3d, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_cf3d::new_T(r), inserted)
    }
}

impl __tree_PropertyKey_fe47___emplace_unique_PropertyKey_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_PropertyKey_ref_PropertyKey_ref_const_fdb7a(
        this: *const Self,
        __key: *const PropertyKey,
        __args2: *const PropertyKey,
    ) -> pair<__tree_iterator_PropertyKey_d74c, bool> {
        let mut parts = __tree_PropertyKey_fe47::__find_equal_PropertyKey((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_PropertyKey_fe47::__Cr___construct_node_T_2042_cb3b5((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_PropertyKey_fe47::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e764::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_e764::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_PropertyKey_d74c, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_PropertyKey_d74c::new_T(r),
            inserted,
        )
    }
}

impl __tree_PropertyKey_fe47___emplace_unique_PropertyKey_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_PropertyKey_ref_PropertyKey_ref_const_d6416(
        this: *const Self,
        __key: *const PropertyKey,
        __args2: *mut PropertyKey,
    ) -> pair<__tree_iterator_PropertyKey_d74c, bool> {
        let mut parts = __tree_PropertyKey_fe47::__find_equal_PropertyKey((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_PropertyKey_fe47::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_PropertyKey_fe47::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e764::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_e764::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_PropertyKey_d74c, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_PropertyKey_d74c::new_T(r),
            inserted,
        )
    }
}

impl __tree_ValueNode_ptr_6a81___emplace_unique_ValueNode_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_ValueNode_ptr_ref(
        this: *const Self,
        __key: *const *mut ValueNode,
        __args2: *mut *mut ValueNode,
    ) -> pair<__tree_iterator_ValueNode_ptr_d29b, bool> {
        let mut parts = __tree_ValueNode_ptr_6a81::__Cr___find_equal_T_1944_48061((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_ValueNode_ptr_6a81::__Cr___construct_node_T_2042_acfff((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_ValueNode_ptr_6a81::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_e533_5e533::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_e533_5e533::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ValueNode_ptr_d29b, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_ValueNode_ptr_d29b::new_T(r),
            inserted,
        )
    }
}

impl __tree_9077___emplace_unique_pair_const_i8_ptr_const_i8_ptr_Lambda_1090 {
    #[inline]
    pub unsafe fn call_pair_const_i8_ptr_const_i8_ptr_ref(
        this: *const Self,
        __args2: *mut pair<*const i8, *const i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut h = __tree_9077::__construct_node_pair_const_i8_ptr_const_i8_ptr((*this).this_, __args2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_9077::__Cr___find_equal_T_1944_a2103((*this).this_, __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::__get_value(__Cr_unique_ptr_8b37_18b37::__Cr_op_arrow_const_1ffd7(&raw const h)));
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_9077::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_8b37_18b37::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_8b37_18b37::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_315e___emplace_unique_e50d_Lambda_1090 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d01, bool> {
        let mut h = __tree_315e::__construct_node_6210((*this).this_, __args2, __args2_2, __args2_3);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_315e::__Cr___find_equal_T_1944_a2103(
            (*this).this_,
            __Cr___tree_node_c55ed::<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>::__get_value(
                unique_ptr_f057::__Cr_op_arrow_const_1ffd7(&raw const h),
            ),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_315e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f057::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f057::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3d01, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3d01::new_T(r), inserted)
    }
}

impl __tree_f258___emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref_Lambda_1090 {
    #[inline]
    pub unsafe fn call_u8_ptr_ref(
        this: *const Self,
        __args2: *mut u8,
        __args2_2: *mut PageMemoryRegion,
    ) -> pair<__tree_iterator_6932, bool> {
        let mut h = __tree_f258::__construct_node_u8_ptr_PageMemoryRegion_ptr_ref((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_f258::__find_equal_a7e1(
            (*this).this_,
            __tree_node_b1f7::__get_value(unique_ptr_ddfa::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b1f7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_f258::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_b1f7, __tree_node_base_void_ptr>(
                    unique_ptr_ddfa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_ddfa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_6932, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_6932::new_T(r), inserted)
    }
}

impl __tree_6390___emplace_unique_u32_ref_i32_Lambda_1090 {
    #[inline]
    pub unsafe fn call_u32_ref(
        this: *const Self,
        __args2: *mut u32,
        __args2_2: *mut i32,
    ) -> pair<__tree_iterator_730f, bool> {
        let mut h = __tree_6390::__construct_node_u32_ref_i32((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_6390::__find_equal_pair_const_i32_i32(
            (*this).this_,
            __tree_node___value_type_i32_i32_void_ptr::__get_value(unique_ptr_1328::__Cr_op_arrow_const_1ffd7(
                &raw const h,
            )),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1328::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_730f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_730f::new_T(r), inserted)
    }
}

impl __tree_3773___emplace_unique_Block_ptr_ref_0d04_Lambda_1090 {
    #[inline]
    pub unsafe fn call_Block_ptr_ref(
        this: *const Self,
        __args2: *mut *mut Block,
        __args2_2: *mut *mut BlockSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        let mut h = __tree_3773::__construct_node_Block_ptr_ref_17f9((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_3773::__find_equal_a4f2(
            (*this).this_,
            __tree_node_3bdf::__get_value(unique_ptr_5794::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_3773::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_node_base_void_ptr>(
                    unique_ptr_5794::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5794::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_914e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_914e::new_T(r), inserted)
    }
}

impl __tree_3773___emplace_unique_3aff_Lambda_1090 {
    #[inline]
    pub unsafe fn call_JumpStatement_ptr_ref(
        this: *const Self,
        __args2: *mut *mut JumpStatement,
        __args2_2: *mut *mut JumpStatementSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        let mut h = __tree_3773::__construct_node_65dc((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_3773::__find_equal_a4f2(
            (*this).this_,
            __tree_node_3bdf::__get_value(unique_ptr_5794::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_3773::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_node_base_void_ptr>(
                    unique_ptr_5794::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5794::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_914e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_914e::new_T(r), inserted)
    }
}

impl __tree_3773___emplace_unique_Suspend_ptr_ref_30ca_Lambda_1090 {
    #[inline]
    pub unsafe fn call_Suspend_ptr_ref(
        this: *const Self,
        __args2: *mut *mut Suspend,
        __args2_2: *mut *mut SuspendSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        let mut h = __tree_3773::__construct_node_Suspend_ptr_ref_8dd2((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_3773::__find_equal_a4f2(
            (*this).this_,
            __tree_node_3bdf::__get_value(unique_ptr_5794::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_3773::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_node_base_void_ptr>(
                    unique_ptr_5794::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5794::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_914e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_914e::new_T(r), inserted)
    }
}

impl __tree_3773___emplace_unique_8a05_Lambda_1090 {
    #[inline]
    pub unsafe fn call_SwitchStatement_ptr_ref(
        this: *const Self,
        __args2: *mut *mut SwitchStatement,
        __args2_2: *mut *mut SwitchStatementSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        let mut h = __tree_3773::__construct_node_ff9b((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_3773::__find_equal_a4f2(
            (*this).this_,
            __tree_node_3bdf::__get_value(unique_ptr_5794::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_3773::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_node_base_void_ptr>(
                    unique_ptr_5794::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5794::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_914e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_914e::new_T(r), inserted)
    }
}

impl __tree_3773___emplace_unique_Throw_ptr_ref_02a7_Lambda_1090 {
    #[inline]
    pub unsafe fn call_Throw_ptr_ref(
        this: *const Self,
        __args2: *mut *mut Throw,
        __args2_2: *mut *mut ThrowSourceRanges,
    ) -> pair<__tree_iterator_914e, bool> {
        let mut h = __tree_3773::__construct_node_Throw_ptr_ref_48d6((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_3773::__find_equal_a4f2(
            (*this).this_,
            __tree_node_3bdf::__get_value(unique_ptr_5794::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3bdf>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_3773::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_3bdf, __tree_node_base_void_ptr>(
                    unique_ptr_5794::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5794::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_914e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_914e::new_T(r), inserted)
    }
}

impl __tree_6cd1 {
    #[inline]
    pub unsafe fn __emplace_hint_unique_HeapObjectHeader_ptr_ref(
        this: *mut Self,
        __p: __tree_const_iterator_6c4e,
        __args: *const *mut HeapObjectHeader,
    ) -> pair<__tree_iterator_026f, bool> {
        __try_key_extraction_7189(
            __tree_6cd1___emplace_hint_unique_HeapObjectHeader_ptr_ref_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_6cd1___emplace_hint_unique_HeapObjectHeader_ptr_ref_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_HeapObjectHeader_ptr(
        this: *mut Self,
        __hint: __tree_const_iterator_6c4e,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const *mut HeapObjectHeader,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<
            *mut HeapObjectHeader,
            __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
        >(
            __hint,
            __tree_const_iterator_6c4e::__Cr_new_T_f762f(Self::end::<
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(this)),
        ) || (*Self::__Cr_value_comp_675a7(this))
            .__Cr_call_T_T_const_2b0dd(*__v, *__tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<
                *mut HeapObjectHeader,
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(
                prior,
                __tree_const_iterator_6c4e::__Cr_new_T_f762f(Self::begin::<
                    __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                >(this)),
            ) || {
                let this_2 = Self::__Cr_value_comp_675a7(this) as *const __Cr_less_755af<*mut HeapObjectHeader>;
                let p_3 = __tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(__tree_const_iterator_6c4e::op_dec(
                    &raw mut prior,
                ));
                (*this_2).__Cr_call_T_T_const_2b0dd(*p_3, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_, &raw mut (*__hint.__ptr_).__left_
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>>(prior.__ptr_)).base.__right_);
            }
            // __v <= *prev(__hint)
            return Self::__Cr___find_equal_T_1944_54ea9(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this))
            .__Cr_call_T_T_const_2b0dd(*__tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<
                *mut HeapObjectHeader,
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(__hint, 1);
            if __Cr_op_eq_T_T_750d1::<
                *mut HeapObjectHeader,
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(
                next,
                __tree_const_iterator_6c4e::__Cr_new_T_f762f(Self::end::<
                    __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                >(this)),
            ) || (*Self::__Cr_value_comp_675a7(this)).__Cr_call_T_T_const_2b0dd(
                *__v,
                *__tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const next),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_6c4e::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                        >(__hint.__ptr_))
                        .base
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__Cr___find_equal_T_1944_54ea9(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }
}

impl __tree_f2f9 {
    #[inline]
    pub unsafe fn __emplace_hint_unique_usize_WasmCode_ptr_ref(
        this: *mut Self,
        __p: __tree_const_iterator_dbcb,
        __args: *mut usize,
        __args_3: *mut *mut WasmCode,
    ) -> pair<__tree_iterator_d237, bool> {
        __try_key_extraction_usize_Lambda_a93d(
            __tree_f2f9___emplace_hint_unique_usize_WasmCode_ptr_ref_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_f2f9___emplace_hint_unique_usize_WasmCode_ptr_ref_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_3,
        )
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_33a40(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_091df(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<usize, *mut WasmCode>, __tree_node_77c2>(
            i,
            Self::end::<__tree_node_77c2>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node_77c2>(this, __tree_const_iterator_dbcb::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_AddressRegion_e6d1 {
    #[inline]
    pub unsafe fn __emplace_hint_unique_AddressRegion_ref(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __args: *const AddressRegion,
    ) -> pair<__tree_iterator_AddressRegion_88b2, bool> {
        __try_key_extraction_AddressRegion_992a(
            __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_ref_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_ref_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_AddressRegion(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __args: *mut AddressRegion,
    ) -> pair<__tree_iterator_AddressRegion_88b2, bool> {
        __try_key_extraction_AddressRegion_f047(
            __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_AddressRegion(
        this: *const Self,
        __v: *const AddressRegion,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<AddressRegion_StartAddressLess, AddressRegion>::new(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res =
                __Cr___lazy_synth_three_way_comparator_e8545::<AddressRegion_StartAddressLess, AddressRegion>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<AddressRegion, AddressRegion>::__get_value(rt_),
                );
            if __lazy_compare_result::<AddressRegion_StartAddressLess, AddressRegion>::__Cr___less_const_cff97(
                &raw const comp_res,
            ) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >((*rt_).base.base.__left_);
            } else if __lazy_compare_result::<AddressRegion_StartAddressLess, AddressRegion>::__Cr___greater_const_2066c(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >((*rt_).base.__right_);
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_AddressRegion(
        this: *mut Self,
        __v: *const AddressRegion,
    ) -> __tree_iterator_AddressRegion_88b2 {
        __tree_iterator_AddressRegion_88b2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_AddressRegion(this, __v),
        )
    }

    pub unsafe fn __find_equal_AddressRegion(
        this: *mut Self,
        __v: *const AddressRegion,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<AddressRegion_StartAddressLess, AddressRegion>::new(
            transparent,
        );
        loop {
            let comp_res =
                __Cr___lazy_synth_three_way_comparator_e8545::<AddressRegion_StartAddressLess, AddressRegion>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<AddressRegion, AddressRegion>::__get_value(nd),
                );
            if __lazy_compare_result::<AddressRegion_StartAddressLess, AddressRegion>::__Cr___less_const_cff97(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<AddressRegion_StartAddressLess, AddressRegion>::__Cr___greater_const_2066c(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_AddressRegion___tree_const_iterator_AddressRegion_518b(
        this: *mut Self,
        __hint: __tree_const_iterator_AddressRegion_518b,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const AddressRegion,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            __hint,
            __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(Self::end::<
                __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
            >(this)),
        ) || (*Self::__Cr_value_comp_675a7(this))
            .call(*__v, *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                prior,
                __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(Self::begin::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >(this)),
            ) || {
                let this_1 = Self::__Cr_value_comp_675a7(this) as *const AddressRegion_StartAddressLess;
                let a_2 = *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(
                    __tree_const_iterator_AddressRegion_518b::op_dec(&raw mut prior),
                );
                (*this_1).call(a_2, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_, &raw mut (*__hint.__ptr_).__left_
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(prior.__ptr_)).base.__right_);
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_AddressRegion(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this))
            .call(*__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                __hint, 1,
            );
            if __Cr_op_eq_T_T_750d1::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                next,
                __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(Self::end::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >(this)),
            ) || (*Self::__Cr_value_comp_675a7(this))
                .call(*__v, *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_AddressRegion_518b::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                        >(__hint.__ptr_))
                        .base
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_AddressRegion(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }
}

impl __tree_6cd1___emplace_hint_unique_HeapObjectHeader_ptr_ref_Lambda_1109 {
    #[inline]
    pub unsafe fn call_HeapObjectHeader_ptr_ref(
        this: *const Self,
        __key: *const *mut HeapObjectHeader,
        __args2: *const *mut HeapObjectHeader,
    ) -> pair<__tree_iterator_026f, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts =
            __tree_6cd1::__find_equal_HeapObjectHeader_ptr((*this).this_, (*this).__p, &raw mut dummy, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6cd1::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_6cd1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4d60::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4d60::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_026f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_026f::new_T(r), inserted)
    }
}

impl __tree_4dd3___emplace_hint_unique_usize_unique_ptr_WasmCode_Lambda_1109 {
    #[inline]
    pub unsafe fn call_unique_ptr_WasmCode_ref(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut unique_ptr_WasmCode,
    ) -> pair<__tree_iterator_af71, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_4dd3::__find_equal___tree_node_base_void_ptr_ptr_ref(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f73a>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4dd3::__Cr___construct_node_T_T_2042_3f911((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_4dd3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_f73a, __tree_node_base_void_ptr>(
                    unique_ptr_aae5::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_aae5::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af71, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af71::new_T(r), inserted)
    }
}

impl __tree_ca2a___emplace_hint_unique_usize_ref_JitAllocation_ref_Lambda_1109 {
    #[inline]
    pub unsafe fn call_JitAllocation_ref(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
        __args2_3: *mut ThreadIsolation_JitAllocation,
    ) -> pair<__tree_iterator_a99e, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_ca2a::__find_equal_usize((*this).this_, (*this).__p, &raw mut dummy, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8e5b>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_ca2a::__construct_node_usize_ref_JitAllocation_ref((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_ca2a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                    unique_ptr_85d2::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_85d2::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a99e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a99e::new_T(r), inserted)
    }
}

impl __tree_f2f9___emplace_hint_unique_usize_WasmCode_ptr_ref_Lambda_1109 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut *mut WasmCode,
    ) -> pair<__tree_iterator_d237, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_f2f9::__find_equal___tree_node_base_void_ptr_ptr_ref(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_77c2>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f2f9::__Cr___construct_node_T_T_2042_fcdc5((*this).this_, *__args2, *__args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_f2f9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_77c2, __tree_node_base_void_ptr>(
                    unique_ptr_e57e::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_e57e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d237, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d237::new_T(r), inserted)
    }
}

impl __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_ref_Lambda_1109 {
    #[inline]
    pub unsafe fn __Cr_call_AddressRegion_ref_AddressRegion_ref_const_f96b4(
        this: *const Self,
        __key: *const AddressRegion,
        __args2: *const AddressRegion,
    ) -> pair<__tree_iterator_AddressRegion_88b2, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_AddressRegion_e6d1::__find_equal_AddressRegion___tree_const_iterator_AddressRegion_518b(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_AddressRegion_e6d1::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_AddressRegion_e6d1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_dc55::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_dc55::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_AddressRegion_88b2, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_AddressRegion_88b2::new_T(r),
            inserted,
        )
    }
}

impl __tree_AddressRegion_e6d1___emplace_hint_unique_AddressRegion_Lambda_1109 {
    #[inline]
    pub unsafe fn __Cr_call_AddressRegion_ref_AddressRegion_ref_const_90943(
        this: *const Self,
        __key: *const AddressRegion,
        __args2: *mut AddressRegion,
    ) -> pair<__tree_iterator_AddressRegion_88b2, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_AddressRegion_e6d1::__find_equal_AddressRegion___tree_const_iterator_AddressRegion_518b(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_AddressRegion_e6d1::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_AddressRegion_e6d1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_dc55::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_dc55::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_AddressRegion_88b2, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_AddressRegion_88b2::new_T(r),
            inserted,
        )
    }
}

impl __tree_String16_f71d___emplace_hint_unique_String16_ref_Lambda_1109 {
    #[inline]
    pub unsafe fn call_String16_ref(
        this: *const Self,
        __key: *const String16,
        __args2: *const String16,
    ) -> pair<__tree_iterator_String16_7ea0, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_String16_f71d::__find_equal_String16___tree_const_iterator_String16_d93e(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<String16, String16>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_String16_f71d::__construct_node_String16_ref((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_String16_f71d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<String16, String16>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_0150::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_0150::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_String16_7ea0, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_String16_7ea0::new_T(r),
            inserted,
        )
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __insert_range_unique_const_u16_ptr_const_u16_ptr(
        this: *mut Self,
        mut __first: *const u16,
        __last: *const u16,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<u16>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u16>, __tree_node_base_void_ptr>(
                    unique_ptr_bdbe::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_db0f1(this, *__first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u16>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u16>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_51565<u16>>(this))));
        while __first != __last {
            __try_key_extraction_u16_Lambda_Lambda_u16_ref(
                __tree_u16_less_u16_allocator_u16___insert_range_unique_const_u16_ptr_const_u16_ptr_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_u16_less_u16_allocator_u16___insert_range_unique_const_u16_ptr_const_u16_ptr_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_u16(this: *mut Self, __key: *const u16) -> __tree_iterator_u16_be7a {
        let mut parts = Self::__find_equal_u16_ref(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_51565<u16>>(this);
        }
        __tree_iterator_u16_be7a::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u16>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn find_u16_const(this: *const Self, __key: *const u16) -> __tree_const_iterator_u16_c121 {
        let mut parts = Self::__find_equal_u16(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_51565<u16>>(this);
        }
        __tree_const_iterator_u16_c121::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u16>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_u16(
        this: *const Self,
        __v: *const u16,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_u16_ref(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node_u16_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_51565<u16>,
        __construct: __tree_u16_less_u16_allocator_u16___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_51565<u16> {
        if __src.is_null() {
            return std::ptr::null_mut::<__Cr___tree_node_51565<u16>>();
        }
        let mut new_node = __tree_u16_less_u16_allocator_u16___copy_construct_tree_Lambda::call_u16_ref(
            &raw const __construct,
            *<__Cr___tree_node_51565<u16>>::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_2a29::new_T_T_176(
            Self::__construct_from_tree_Lambda___tree_node_u16_void_ptr_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<u16>>(
                    (*__src).base.__left_,
                ),
                __construct,
            ),
            __tree_u16_less_u16_allocator_u16___tree_deleter::new(this as *mut allocator<__Cr___tree_node_51565<u16>>),
        );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda___tree_node_u16_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<u16>>(
                (*__src).__right_,
            ),
            __construct,
        );
        let new_node_ptr = unique_ptr_bdbe::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u16>,
            __tree_node_base_void_ptr,
        >(unique_ptr_2a29::release(&raw mut left));
        (*new_node_ptr).__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u16>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_51565<u16>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_51565<u16>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_u16_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_51565<u16>,
    ) -> *mut __Cr___tree_node_51565<u16> {
        Self::__construct_from_tree_Lambda___tree_node_u16_void_ptr_ptr(
            this,
            __src,
            __tree_u16_less_u16_allocator_u16___copy_construct_tree_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
        )
    }

    pub unsafe fn ctor___tree_u16_less_u16_allocator_u16_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits_2567::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator<__Cr___tree_node_51565<u16>>,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u16>,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node_u16_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_51565<u16>>(__t),
        ));
        (*Self::__root::<__Cr___tree_node_51565<u16>>(this)).__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __erase_unique_u16(this: *mut Self, __k: *const u16) -> usize {
        let i = Self::find_u16(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<u16, __Cr___tree_node_51565<u16>>(i, Self::end::<__Cr___tree_node_51565<u16>>(this)) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__Cr___tree_node_51565<u16>>(
            this,
            __tree_const_iterator_u16_c121::__Cr_new_T_f762f(i),
        );
        1
    }

    pub unsafe fn __count_unique_u16(this: *const Self, __k: *const u16) -> usize {
        let mut rt_ = Self::__root::<__Cr___tree_node_51565<u16>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_u16_u16_u16::call_u16_ref(
                *__k,
                *<__Cr___tree_node_51565<u16>>::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u16>,
                >((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<u16>,
                >((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_48ae {
    #[inline]
    pub unsafe fn __insert_range_unique_ff2c(
        this: *mut Self,
        mut __first: __map_iterator<__tree_iterator_8fad>,
        __last: __map_iterator<__tree_iterator_8fad>,
    ) {
        if __Cr_op_eq_T_T_414b9::<
            base_Vector_d161b<u32>,
            *mut Tree,
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(__first, __last)
        {
            return;
        }
        if Self::__root::<
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(this)
        .is_null()
        {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_a04f_ba04f::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_5884d(
                        this,
                        __map_iterator::<__tree_iterator_8fad>::__Cr_op_deref_const_c8ca7(&raw const __first),
                    ))
                    .0,
                )),
            );
            __map_iterator::<__tree_iterator_8fad>::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(this))));
        while __Cr_op_ne_T_T_c0603::<
            base_Vector_d161b<u32>,
            *mut Tree,
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(__first, __last)
        {
            __try_key_extraction_Vector_const_u32_65cc(
                __tree_48ae___insert_range_unique_ff2c_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_48ae___insert_range_unique_ff2c_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_iterator::<__tree_iterator_8fad>::__Cr_op_deref_const_c8ca7(&raw const __first),
            );
            __map_iterator::<__tree_iterator_8fad>::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn find_Vector_const_u32(this: *mut Self, __key: *const base_Vector_d161b<u32>) -> __tree_iterator_8fad {
        let mut parts = Self::__find_equal_Vector_const_u32(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
            >(this);
        }
        __tree_iterator_8fad::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(*match_))
    }

    pub unsafe fn __find_equal_7862(
        this: *mut Self,
        __v: *const pair_const_Vector_const_u32_Tree_ptr,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_40e8::__Cr_new_T_ce5c9(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_40e8::__Cr_call_T_T_const_e64d1(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >::__get_value(nd),
                );
            if __lazy_compare_result_0b56::__Cr___less_const_ff2bd(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_Vector_const_u32_Tree_ptr,
                                pair_const_Vector_const_u32_Tree_ptr,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_0b56::__Cr___greater_const_c222e(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_Vector_const_u32_Tree_ptr,
                                pair_const_Vector_const_u32_Tree_ptr,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_Vector_const_u32(
        this: *mut Self,
        __v: *const base_Vector_d161b<u32>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp(this);
        let comp = __lazy_synth_three_way_comparator_aca2::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_aca2::__Cr_call_T_T_const_8a143(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >::__get_value(nd),
                );
            if __lazy_compare_result_0b56::__Cr___less_const_ff2bd(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_Vector_const_u32_Tree_ptr,
                                pair_const_Vector_const_u32_Tree_ptr,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result_0b56::__Cr___greater_const_c222e(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_Vector_const_u32_Tree_ptr,
                                pair_const_Vector_const_u32_Tree_ptr,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_string_view_1a31 {
    #[inline]
    pub unsafe fn __insert_range_unique_6427(
        this: *mut Self,
        mut __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_string_view_void_ptr>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_view_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_717e::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_0119b(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_view_void_ptr,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_string_view_void_ptr,
            __tree_node_base_void_ptr,
        >(Self::__root::<__tree_node_string_view_void_ptr>(this))));
        while __first != __last {
            __try_key_extraction_string_view_7b80(
                __tree_string_view_1a31___insert_range_unique_6427_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_string_view_1a31___insert_range_unique_6427_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    pub unsafe fn __Cr___find_equal_string_view_string_view_ref_1944_96cb6(
        this: *mut Self,
        __v: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_string_view_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_string_view_string_view::call_string_view_ref_string_view_ref(
                    *__v,
                    *__tree_node_string_view_void_ptr::__get_value(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_view_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_view_void_ptr,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_string_view_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_view_void_ptr,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_view_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_string_view(
        this: *const Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> usize {
        let mut rt_ = Self::__root::<__tree_node_string_view_void_ptr>(this);
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_less_string_view_d620::call_string_view_ref_string_view_ref(
                    *__k,
                    *__tree_node_string_view_void_ptr::__get_value(rt_),
                );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_view_void_ptr,
                >((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node_string_view_void_ptr,
                >((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_u16_less_u16_allocator_u16___insert_range_unique_const_u16_ptr_const_u16_ptr_Lambda_1186 {
    #[inline]
    pub unsafe fn call_u16_ref(this: *const Self, __key: *const u16, __val: *const u16) {
        if (*__tree_u16_less_u16_allocator_u16::__Cr_value_comp_675a7((*this).this_))
            .call_u16_ref(*<__Cr___tree_node_51565<u16>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_u16_less_u16_allocator_u16::__Cr___construct_node_T_2042_db0f1((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_u16_less_u16_allocator_u16::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<u16>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u16>, __tree_node_base_void_ptr>(
                    unique_ptr_bdbe::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_bdbe::release(&raw mut nd);
        } else {
            let mut parts = __tree_u16_less_u16_allocator_u16::__find_equal_u16_ref((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 =
                    __tree_u16_less_u16_allocator_u16::__Cr___construct_node_T_2042_db0f1((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_u16_less_u16_allocator_u16::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_51565<u16>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_bdbe::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_ca2a___insert_range_unique_192b_Lambda_1186 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_const_usize_JitAllocation_ref_co(
        this: *const Self,
        __key: *const usize,
        __val: *mut pair<usize, ThreadIsolation_JitAllocation>,
    ) {
        if (*__tree_ca2a::__Cr_value_comp_675a7((*this).this_))
            .__Cr_call_T_usize_ref_const_0b88f(__tree_node_8e5b::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_ca2a::__construct_node_d171((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_ca2a::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_8e5b,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                    unique_ptr_85d2::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_85d2::release(&raw mut nd);
        } else {
            let mut parts = __tree_ca2a::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_ca2a::__construct_node_d171((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_ca2a::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8e5b, __tree_node_base_void_ptr>(
                        unique_ptr_85d2::release(&raw mut nd_2),
                    ),
                );
            }
        }
    }
}

impl __tree_48ae___insert_range_unique_ff2c_Lambda_1186 {
    #[inline]
    pub unsafe fn call_Vector_const_u32_ref(
        this: *const Self,
        __key: *const base_Vector_d161b<u32>,
        __val: *mut pair_const_Vector_const_u32_Tree_ptr,
    ) {
        if (*__tree_48ae::value_comp((*this).this_)).call_pair_const_Vector_const_u32_Tree_ptr_ref(__Cr___tree_node_c55ed::<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>::__get_value(*(*this).__max_node), *__key) {
            // __key > __max_node
            let mut nd = __tree_48ae::__Cr___construct_node_T_2042_5884d((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_48ae::__insert_node_at((*this).this_, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>, __tree_end_node___tree_node_base_void_ptr_ptr>(*(*this).__max_node), &raw mut (**(*this).__max_node).base.__right_, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>, __tree_node_base_void_ptr>(__Cr_unique_ptr_a04f_ba04f::__Cr_get_const_01239(&raw const nd)));
            *(*this).__max_node = __Cr_unique_ptr_a04f_ba04f::release(&raw mut nd);
        } else {
            let mut parts = __tree_48ae::__find_equal_Vector_const_u32((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_48ae::__Cr___construct_node_T_2042_5884d((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_48ae::__insert_node_at((*this).this_, *parent, child, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>, __tree_node_base_void_ptr>(__Cr_unique_ptr_a04f_ba04f::release(&raw mut nd_2)));
            }
        }
    }
}

impl __tree_22e9___insert_range_unique_cc9b_Lambda_1186 {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref_pair_1e97_ref_const(
        this: *const Self,
        __key: *const InstructionOperand,
        __val: *const pair<InstructionOperand, *mut Assessment>,
    ) {
        if (*__tree_22e9::value_comp((*this).this_))
            .call_pair_1e97_ref(__tree_node_084e::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            let mut nd = __tree_22e9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_22e9::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_084e,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                    unique_ptr_1716::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_1716::release(&raw mut nd);
        } else {
            let mut parts = __tree_22e9::__find_equal_InstructionOperand_ref((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_22e9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_22e9::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_084e, __tree_node_base_void_ptr>(
                        unique_ptr_1716::release(&raw mut nd_2),
                    ),
                );
            }
        }
    }
}

impl __tree_string_f36e___insert_range_unique_const_string_ptr_eb1e_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_b9eda(
        this: *const Self,
        __key: *const basic_string<i8>,
        __val: *const basic_string<i8>,
    ) {
        if (*__tree_string_f36e::__Cr_value_comp_675a7((*this).this_)).__Cr_call_string_ref_string_ref_const_a9e2f(
            __tree_node_string_void_ptr::__get_value(*(*this).__max_node),
            __key,
        ) {
            // __key > __max_node
            let mut nd = __tree_string_f36e::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_string_f36e::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_23fa::release(&raw mut nd);
        } else {
            let mut parts = __tree_string_f36e::__Cr___find_equal_string_ref_1944_8ac23((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_string_f36e::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_f36e::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_string_void_ptr,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_23fa::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_string_view_1a31___insert_range_unique_6427_Lambda_1186 {
    #[inline]
    pub unsafe fn call_string_view_ref(
        this: *const Self,
        __key: *const basic_string_view<i8, char_traits_i8>,
        __val: *const basic_string_view<i8, char_traits_i8>,
    ) {
        if (*__tree_string_view_1a31::__Cr_value_comp_675a7((*this).this_))
            .call_string_view_ref(*__tree_node_string_view_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_string_view_1a31::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_string_view_1a31::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_view_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_string_view_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_717e::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_717e::release(&raw mut nd);
        } else {
            let mut parts =
                __tree_string_view_1a31::__Cr___find_equal_string_view_string_view_ref_1944_96cb6((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_string_view_1a31::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_view_1a31::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_string_view_void_ptr,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_717e::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_40f9___insert_range_unique_bcda_Lambda_1186 {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        this: *const Self,
        __key: *const tuple_ValueNode_ptr_i32,
        __val: *const tuple_ValueNode_ptr_i32,
    ) {
        if (*__tree_40f9::value_comp((*this).this_)).call_tuple_ValueNode_ptr_i32_ref(
            __Cr___tree_node_c55ed::<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>::__get_value(
                *(*this).__max_node,
            ),
            __key,
        ) {
            // __key > __max_node
            let mut nd = __tree_40f9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_40f9::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_2770::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_2770::release(&raw mut nd);
        } else {
            let mut parts = __tree_40f9::__find_equal_tuple_ValueNode_ptr_i32((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_40f9::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_40f9::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_2770::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_ElementsKind_2161___insert_range_unique_fe66_Lambda_1186 {
    #[inline]
    pub unsafe fn call_ElementsKind_ref(this: *const Self, __key: *const ElementsKind, __val: *const ElementsKind) {
        if (*__tree_u8_less_u8_allocator_u8::__Cr_value_comp_675a7((*this).this_))
            .__Cr_call_T_T_const_8442f(*<__Cr___tree_node_51565<u8>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_u8_less_u8_allocator_u8::__Cr___construct_node_T_2042_db0f1((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_u8_less_u8_allocator_u8::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<u8>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_node_base_void_ptr>(
                    unique_ptr_9a34::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_9a34::release(&raw mut nd);
        } else {
            let mut parts = __tree_u8_less_u8_allocator_u8::__find_equal_ElementsKind((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 =
                    __tree_u8_less_u8_allocator_u8::__Cr___construct_node_T_2042_db0f1((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_u8_less_u8_allocator_u8::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u8>, __tree_node_base_void_ptr>(
                        unique_ptr_9a34::release(&raw mut nd_2),
                    ),
                );
            }
        }
    }
}

impl __tree_d3a8___insert_range_unique_cb77_Lambda_1186 {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref_InstructionOperand_ref_c(
        this: *const Self,
        __key: *const InstructionOperand,
        __val: *const InstructionOperand,
    ) {
        if (*__tree_d3a8::value_comp((*this).this_)).call(
            __Cr___tree_node_c55ed::<InstructionOperand, InstructionOperand>::__get_value(*(*this).__max_node),
            __key,
        ) {
            // __key > __max_node
            let mut nd = __tree_d3a8::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_d3a8::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d5b1::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_d5b1::release(&raw mut nd);
        } else {
            let mut parts = __tree_d3a8::__find_equal_InstructionOperand((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_d3a8::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_d3a8::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_d5b1::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_PropertyKey_fe47___insert_range_unique_a88f_Lambda_1186 {
    #[inline]
    pub unsafe fn call_PropertyKey_ref(this: *const Self, __key: *const PropertyKey, __val: *const PropertyKey) {
        if (*__tree_PropertyKey_fe47::value_comp((*this).this_)).call_PropertyKey_ref(
            *__Cr___tree_node_c55ed::<PropertyKey, PropertyKey>::__get_value(*(*this).__max_node),
            *__key,
        ) {
            // __key > __max_node
            let mut nd = __tree_PropertyKey_fe47::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_PropertyKey_fe47::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_e764::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_e764::release(&raw mut nd);
        } else {
            let mut parts = __tree_PropertyKey_fe47::__find_equal_PropertyKey((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_PropertyKey_fe47::__Cr___construct_node_T_2042_cb3b5((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_PropertyKey_fe47::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<PropertyKey, PropertyKey>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_e764::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_ffef {
    #[inline]
    pub unsafe fn find_u32(this: *mut Self, __key: *const u32) -> __tree_iterator_0811 {
        let mut parts = Self::__Cr___find_equal_u32_ref_1944_76ddb(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_e1ab>(this);
        }
        __tree_iterator_0811::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_e1ab,
        >(*match_))
    }
}

impl __tree_Node_ptr_f7d2 {
    #[inline]
    pub unsafe fn find_Node_ptr(this: *mut Self, __key: *const *mut Node) -> __tree_iterator_Node_ptr_1473 {
        let mut parts = Self::__Cr___find_equal_T_1944_48061(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(this);
        }
        __tree_iterator_Node_ptr_1473::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
        >(*match_))
    }
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn find_pair_usize_usize_const(
        this: *const Self,
        __key: *const pair<usize, usize>,
    ) -> __tree_const_iterator_b3e7 {
        let mut parts = Self::__find_equal_pair_usize_usize(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<
                __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
            >(this);
        }
        __tree_const_iterator_b3e7::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_pair_usize_usize(
        this: *const Self,
        __v: *const pair<usize, usize>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_pair_usize_usize_ref(this as *mut Self, __v)
    }
}

impl __tree_f9ff {
    #[inline]
    pub unsafe fn find_InlinedAllocation_ptr(
        this: *const Self,
        __key: *const *mut InlinedAllocation,
    ) -> __tree_const_iterator_03b5 {
        let mut parts = Self::__find_equal_InlinedAllocation_ptr(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_03b5::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<*mut InlinedAllocation, *mut InlinedAllocation>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_InlinedAllocation_ptr(
        this: *const Self,
        __v: *const *mut InlinedAllocation,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_T_1944_48061(this as *mut Self, __v)
    }
}

impl __tree_void_ptr_60f7 {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_void_ptr(
        this: *const Self,
        __v: *const *mut rt::c_void,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<*mut rt::c_void, *mut rt::c_void>::__get_value(rt_),
            );
            if __lazy_compare_result_less_void_ptr_void_ptr_void_ptr::__Cr___less_const_0d09f(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>,
                >((*rt_).base.base.__left_);
            } else if __lazy_compare_result_less_void_ptr_void_ptr_void_ptr::__Cr___greater_const_05def(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>,
                >((*rt_).base.__right_);
            } else {
                return __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_void_ptr(
        this: *mut Self,
        __v: *const *mut rt::c_void,
    ) -> __tree_iterator_void_ptr_6bf1 {
        __tree_iterator_void_ptr_6bf1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_void_ptr(this, __v),
        )
    }
}

impl __tree_203a {
    #[inline]
    pub unsafe fn __upper_bound_multi_usize(this: *mut Self, __v: *const usize) -> __tree_iterator_8a06 {
        Self::__upper_bound_multi_usize___tree_node_b2bc_ptr(
            this,
            __v,
            Self::__root::<__tree_node_b2bc>(this),
            Self::__end_node(this),
        )
    }

    pub unsafe fn __find_leaf_high_pair_const_usize_CodeEntryMapInfo_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair<usize, InstructionStreamMap_CodeEntryMapInfo>,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__tree_node_b2bc>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this))
                    .call_pair_const_usize_CodeEntryMapInfo_ref(__v, __tree_node_b2bc::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                            (*nd).base.base.__left_,
                        );
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b2bc,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                        (*nd).base.__right_,
                    );
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_b2bc,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __lower_bound_multi_usize(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut __tree_node_b2bc,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_iterator_8a06 {
        while !__root.is_null() {
            if !(*Self::__Cr_value_comp_675a7(this))
                .__Cr_call_T_usize_ref_const_0b88f(__tree_node_b2bc::__get_value(__root), *__v)
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_b2bc,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*__root).base.base.__left_,
                );
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*__root).base.__right_,
                );
            }
        }
        __tree_iterator_8a06::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __upper_bound_multi_usize___tree_node_b2bc_ptr(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut __tree_node_b2bc,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_iterator_8a06 {
        while !__root.is_null() {
            if (*Self::__Cr_value_comp_675a7(this))
                .__Cr_call_usize_ref_T_const_b0523(*__v, __tree_node_b2bc::__get_value(__root))
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_b2bc,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*__root).base.base.__left_,
                );
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*__root).base.__right_,
                );
            }
        }
        __tree_iterator_8a06::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __equal_range_multi_usize(
        this: *mut Self,
        __k: *const usize,
    ) -> pair<__tree_iterator_8a06, __tree_iterator_8a06> {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<__tree_node_b2bc>(this);
        let comp = __lazy_synth_three_way_comparator_785c::__Cr_new_T_3d827(Self::__Cr_value_comp_675a7(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_785c::__Cr_call_usize_ref_T_const_37b37(
                &raw const comp,
                *__k,
                __tree_node_b2bc::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_b2bc,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*rt_).base.base.__left_,
                );
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                    (*rt_).base.__right_,
                );
            } else {
                return pair::<__tree_iterator_8a06, __tree_iterator_8a06>::__Cr_new_T_T_155_a811d(
                    Self::__lower_bound_multi_usize(
                        this,
                        __k,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                            (*rt_).base.base.__left_,
                        ),
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_b2bc,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(rt_),
                    ),
                    Self::__upper_bound_multi_usize___tree_node_b2bc_ptr(
                        this,
                        __k,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b2bc>(
                            (*rt_).base.__right_,
                        ),
                        result,
                    ),
                );
            }
        }
        pair::<__tree_iterator_8a06, __tree_iterator_8a06>::__Cr_new_T_T_155_a811d(
            __tree_iterator_8a06::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
            __tree_iterator_8a06::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
        )
    }
}

impl __tree_315e___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_8e2d_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_8e2d_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_dbf3>::destroy_pair_const_string_MeasureUnit_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_dbf3>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_8e2d_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
            >(right),
        );
    }
}

impl __tree_4209___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_d3eb_ptr(this: *mut Self, __ptr: *mut __tree_node_d3eb) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_d3eb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d3eb>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_destroy_T_T_372_0dd5d::<f64>(
            *(*this).__alloc_,
            __tree_node_d3eb::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_d3eb>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_d3eb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d3eb>(right),
        );
    }
}

impl __tree_d3a3___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_84b9_ptr(this: *mut Self, __ptr: *mut __tree_node_84b9) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_84b9_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_84b9>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_84b9>>::destroy_fd44(
            *(*this).__alloc_,
            __tree_node_84b9::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_84b9>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_84b9_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_84b9>(right),
        );
    }
}

impl __tree_a958___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_1ad7_ptr(this: *mut Self, __ptr: *mut __tree_node_1ad7) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_1ad7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1ad7>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_1ad7>>::destroy_pair_const_i32_PerContextData_0(
            *(*this).__alloc_,
            __tree_node_1ad7::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_1ad7>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_1ad7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1ad7>(right),
        );
    }
}

impl __tree_495b___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_05fb_ptr(this: *mut Self, __ptr: *mut __tree_node_05fb) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_05fb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_05fb>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_05fb>>::destroy_2a52(
            *(*this).__alloc_,
            __tree_node_05fb::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_05fb>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_05fb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_05fb>(right),
        );
    }
}

impl __tree_abb5___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_dafc_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<
            __value_type_string_unique_ptr_Calendar,
            pair_const_string_unique_ptr_Calendar,
        >,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_dafc_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_ecf5>::destroy_34ad(*(*this).__alloc_, __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>::__get_value(__ptr));
        allocator_traits::<allocator_ecf5>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_dafc_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_Calendar, pair_const_string_unique_ptr_Calendar>,
            >(right),
        );
    }
}

impl __tree_394d___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_efc7_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_efc7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_54da>::destroy_5b5d(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_43e6, pair_const_string_d470>::__get_value(__ptr),
        );
        allocator_traits::<allocator_54da>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_efc7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_43e6, pair_const_string_d470>,
            >(right),
        );
    }
}

impl __tree_b65c___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_8f77_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_8f77_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_beea>::destroy_349a(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_800c, pair_const_string_efc8>::__get_value(__ptr),
        );
        allocator_traits::<allocator_beea>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_8f77_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_800c, pair_const_string_efc8>,
            >(right),
        );
    }
}

impl __tree_6fc1___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_8b9f_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_8b9f_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_c6d6>::destroy_pair_const_string_OrderedStats_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_OrderedStats, pair_const_string_OrderedStats>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_c6d6>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_8b9f_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_OrderedStats, pair_const_string_OrderedStats>,
            >(right),
        );
    }
}

impl __tree_d41f___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_a0cb_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_a0cb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_f909>::destroy_pair_const_string_PhaseStats_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_PhaseStats, pair_const_string_PhaseStats>::__get_value(__ptr),
        );
        allocator_traits::<allocator_f909>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_a0cb_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_PhaseStats, pair_const_string_PhaseStats>,
            >(right),
        );
    }
}

impl __tree_d40f___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_9f1a_ptr(this: *mut Self, __ptr: *mut __tree_node_9f1a) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_9f1a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_9f1a>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_9f1a>>::destroy_e7fb(
            *(*this).__alloc_,
            __tree_node_9f1a::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_9f1a>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_9f1a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_9f1a>(right),
        );
    }
}

impl __tree_1744___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_0f1e_ptr(this: *mut Self, __ptr: *mut __tree_node_0f1e) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_0f1e_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_0f1e>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_0f1e>>::destroy_c7ac(
            *(*this).__alloc_,
            __tree_node_0f1e::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_0f1e>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_0f1e_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_0f1e>(right),
        );
    }
}

impl __tree_c4d6___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_6a12_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_6a12_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_4deb>::destroy_pair_const_u32_NameMap_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_u32_NameMap, pair_const_u32_NameMap>::__get_value(__ptr),
        );
        allocator_traits::<allocator_4deb>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_6a12_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>,
            >(right),
        );
    }
}

impl __tree_3988___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_43a7_ptr(this: *mut Self, __ptr: *mut __tree_node_43a7) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_43a7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_43a7>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_43a7>>::destroy_397e(
            *(*this).__alloc_,
            __tree_node_43a7::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_43a7>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_43a7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_43a7>(right),
        );
    }
}

impl __tree_4dd3___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_f73a_ptr(this: *mut Self, __ptr: *mut __tree_node_f73a) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_f73a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f73a>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_f73a>>::destroy_5178(
            *(*this).__alloc_,
            __tree_node_f73a::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_f73a>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_f73a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_f73a>(right),
        );
    }
}

impl __tree_c0e8___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_81d7_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_81d7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_f4fb>::__Cr_destroy_T_T_372_f17bb::<*mut Isolate, DefaultForegroundTaskRunner>(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>::__get_value(__ptr),
        );
        allocator_traits::<allocator_f4fb>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_81d7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(right),
        );
    }
}

impl __tree_e08b___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_97bc_ptr(this: *mut Self, __ptr: *mut __tree_node_97bc) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_97bc_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97bc>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_97bc>>::destroy_40d1(
            *(*this).__alloc_,
            __tree_node_97bc::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_97bc>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_97bc_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_97bc>(right),
        );
    }
}

impl __tree_697a___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_e851_ptr(this: *mut Self, __ptr: *mut __tree_node_e851) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_e851_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_e851>>::destroy_58e8(
            *(*this).__alloc_,
            __tree_node_e851::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_e851>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_e851_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_e851>(right),
        );
    }
}

impl __tree_9bbe___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_b6a4_ptr(this: *mut Self, __ptr: *mut __tree_node_b6a4) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_b6a4_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b6a4>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_b6a4>>::destroy_bacb(
            *(*this).__alloc_,
            __tree_node_b6a4::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_b6a4>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_b6a4_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_b6a4>(right),
        );
    }
}

impl __tree_0a02___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_2b94_ptr(this: *mut Self, __ptr: *mut __tree_node_2b94) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_2b94_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_2b94>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_2b94>>::destroy_6549(
            *(*this).__alloc_,
            __tree_node_2b94::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_2b94>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_2b94_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_2b94>(right),
        );
    }
}

impl __tree_5132___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_3e1f_ptr(this: *mut Self, __ptr: *mut __tree_node_3e1f) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_3e1f_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3e1f>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_3e1f>>::destroy_6f62(
            *(*this).__alloc_,
            __tree_node_3e1f::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_3e1f>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_3e1f_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_3e1f>(right),
        );
    }
}

impl __tree_String16_f71d___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_String16_void_ptr_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<String16, String16>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_String16_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<String16, String16>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator___tree_node_String16_void_ptr>::destroy_String16_ptr(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<String16, String16>::__get_value(__ptr),
        );
        allocator_traits::<allocator___tree_node_String16_void_ptr>::__Cr_deallocate_T_T_usize_3a201(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call___tree_node_String16_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<String16, String16>,
            >(right),
        );
    }
}

impl __tree_u16_less_u16_allocator_u16___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_u16_ref(this: *const Self, __val: u16) -> unique_ptr_bdbe {
        __tree_u16_less_u16_allocator_u16::__Cr___construct_node_T_2042_db0f1((*this).this_, __val)
    }
}

impl __tree_9077___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_pair_const_string_const_string_ref(
        this: *const Self,
        __val: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_8b37_18b37 {
        __tree_9077::__construct_node_ae59((*this).this_, __val)
    }
}

impl __tree_2d39___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_string_ref_const_04c9c(
        this: *const Self,
        __val: *const pair_const_string_const_string,
    ) -> __Cr_unique_ptr_473f_6473f {
        __tree_2d39::__Cr___construct_node_pair_const_string_string_ref_pair_const_string_string_ref_2042_17cfe(
            (*this).this_,
            __val,
        )
    }
}

impl __tree_usize_less_usize_allocator_usize___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_usize_ref(this: *const Self, __val: usize) -> unique_ptr_242f {
        __tree_usize_less_usize_allocator_usize::__Cr___construct_node_T_2042_0119b((*this).this_, __val)
    }
}

impl __tree_2d39___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call_pair_const_string_string_ref(
        this: *const Self,
        __lhs: *mut pair_const_string_const_string,
        __rhs: *const pair_const_string_const_string,
    ) {
        __tree_2d39::__assign_value_6a8a(__lhs, __rhs);
    }
}

impl __tree_2d39___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call___tree_node_7f6d_ptr(
        this: *const Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
        __tree_2d39::__Cr___copy_construct_tree___tree_node_7f6d_ptr_0ddfb((*this).this_, __nd)
    }
}

impl __tree_9db1 {
    pub unsafe fn __find_leaf_high_pair_const_usize_i32_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair<usize, i32>,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__tree_node___value_type_usize_i32_void_ptr>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this))
                    .call_pair_const_usize_i32_ref(*__v, *__tree_node___value_type_usize_i32_void_ptr::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __tree_node___value_type_usize_i32_void_ptr,
                        >((*nd).base.base.__left_);
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_usize_i32_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_node___value_type_usize_i32_void_ptr,
                    >((*nd).base.__right_);
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node___value_type_usize_i32_void_ptr,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __emplace_multi_pair_usize_i32(this: *mut Self, __args: pair<usize, i32>) -> __tree_iterator_e025 {
        let mut h = Self::__Cr___construct_node_T_2042_dbad1(this, __args);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child = Self::__find_leaf_high_pair_const_usize_i32_ref(
            this,
            &raw mut parent,
            __tree_node___value_type_usize_i32_void_ptr::__get_value(unique_ptr_50b2::__Cr_op_arrow_const_1ffd7(
                &raw const h,
            )),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node___value_type_usize_i32_void_ptr,
                __tree_node_base_void_ptr,
            >(unique_ptr_50b2::__Cr_get_const_01239(&raw const h)),
        );
        __tree_iterator_e025::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<
            __tree_node___value_type_usize_i32_void_ptr,
        >(unique_ptr_50b2::release(&raw mut h)))
    }
}

impl __tree_LiveRange_ptr_48db {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const *mut LiveRange,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this))
                    .call(*__v, *__Cr___tree_node_c55ed::<*mut LiveRange, *mut LiveRange>::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                        >((*nd).base.base.__left_);
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                    >((*nd).base.__right_);
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __emplace_multi_LiveRange_ptr_ref(
        this: *mut Self,
        __args: *const *mut LiveRange,
    ) -> __tree_iterator_LiveRange_ptr_a8b0 {
        let mut h = Self::__Cr___construct_node_T_2042_cb3b5(this, __args);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            __Cr___tree_node_c55ed::<*mut LiveRange, *mut LiveRange>::__get_value(
                __Cr_unique_ptr_a96e_7a96e::__Cr_op_arrow_const_1ffd7(&raw const h),
            ),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                __tree_node_base_void_ptr,
            >(__Cr_unique_ptr_a96e_7a96e::__Cr_get_const_01239(&raw const h)),
        );
        __tree_iterator_LiveRange_ptr_a8b0::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<
            __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
        >(__Cr_unique_ptr_a96e_7a96e::release(&raw mut h)))
    }

    pub unsafe fn __erase_multi_LiveRange_ptr(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        let mut p = Self::__equal_range_multi_LiveRange_ptr(this, __k);
        let mut r: usize = 0;
        while __Cr_op_ne_T_T_a0ca9::<*mut LiveRange, __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>(
            p.first, p.second,
        ) {
            p.first = Self::erase(this, __tree_const_iterator_LiveRange_ptr_e887::__Cr_new_T_f762f(p.first));
            r = r.wrapping_add(1);
        }
        r
    }

    pub unsafe fn __lower_bound_multi_LiveRange_ptr(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_iterator_LiveRange_ptr_a8b0 {
        while !__root.is_null() {
            if !(*Self::value_comp(this))
                .call(*__Cr___tree_node_c55ed::<*mut LiveRange, *mut LiveRange>::__get_value(__root), *__v)
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                >((*__root).base.base.__left_);
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                >((*__root).base.__right_);
            }
        }
        __tree_iterator_LiveRange_ptr_a8b0::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __upper_bound_multi_LiveRange_ptr(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_iterator_LiveRange_ptr_a8b0 {
        while !__root.is_null() {
            if (*Self::value_comp(this))
                .call(*__v, *__Cr___tree_node_c55ed::<*mut LiveRange, *mut LiveRange>::__get_value(__root))
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                >((*__root).base.base.__left_);
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
                >((*__root).base.__right_);
            }
        }
        __tree_iterator_LiveRange_ptr_a8b0::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __equal_range_multi_LiveRange_ptr(
        this: *mut Self,
        __k: *const *mut LiveRange,
    ) -> pair<__tree_iterator_LiveRange_ptr_a8b0, __tree_iterator_LiveRange_ptr_a8b0> {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<__Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<
            LinearScanAllocator_UnhandledLiveRangeOrdering,
            *mut LiveRange,
        >::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<
                LinearScanAllocator_UnhandledLiveRangeOrdering,
                *mut LiveRange,
            >::call(
                &raw const comp,
                __k,
                __Cr___tree_node_c55ed::<*mut LiveRange, *mut LiveRange>::__get_value(rt_),
            );
            if __lazy_compare_result::<LinearScanAllocator_UnhandledLiveRangeOrdering, *mut LiveRange>::__Cr___less_const_01fe7(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>((*rt_).base.base.__left_);
            } else if __lazy_compare_result::<LinearScanAllocator_UnhandledLiveRangeOrdering, *mut LiveRange>::__Cr___greater_const_b47c7(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>((*rt_).base.__right_);
            } else {
                return pair::<__tree_iterator_LiveRange_ptr_a8b0, __tree_iterator_LiveRange_ptr_a8b0>::__Cr_new_T_T_155_a811d(Self::__lower_bound_multi_LiveRange_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>((*rt_).base.base.__left_), __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_)), Self::__upper_bound_multi_LiveRange_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>((*rt_).base.__right_), result));
            }
        }
        pair::<__tree_iterator_LiveRange_ptr_a8b0, __tree_iterator_LiveRange_ptr_a8b0>::__Cr_new_T_T_155_a811d(
            __tree_iterator_LiveRange_ptr_a8b0::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
            __tree_iterator_LiveRange_ptr_a8b0::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
        )
    }
}

impl __tree_8a3e {
    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_87d32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_5b3f5(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<i32, *mut V8InspectorSessionImpl>, __tree_node_9c0f>(
            i,
            Self::end::<__tree_node_9c0f>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node_9c0f>(this, __tree_const_iterator_7d5c::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_9fc5 {
    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_3296d(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::__Cr_find_usize_ref_1259_091df(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<usize, *mut ThreadIsolation_JitPage>, __tree_node_93b1>(
            i,
            Self::end::<__tree_node_93b1>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_85b33(this, __tree_const_iterator_0dae::__Cr_new_T_f762f(i));
        1
    }
}
